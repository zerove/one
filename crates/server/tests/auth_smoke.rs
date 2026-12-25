//! 鉴权 smoke：真实起服（`server::prepare_server` 同一启动路径）后发原始 HTTP，
//! 覆盖登录 -> 持 token 访问 -> 登出吊销的主链路，以及匿名/错密/损坏头/
//! 只读角色的拒绝路径。拒绝一律断言状态码 + 统一错误信封
//! `{"error":{"code","message"}}` 的精确 code，不只断言非空（见 CONSTRAINTS.md 矩阵要求）。
//!
//! 与 api-server 单元测（tower oneshot）的区别：这里走真实 TcpListener 与
//! hyper 的头解析，能抓到进程内测测不到的线缆级问题（如空 Bearer 头被 hyper 丢弃）。

use std::net::SocketAddr;

use api_server::AuthConfig;
use server::{prepare_server, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

mod common;
use common::temp_db;

const ADMIN_USER: &str = "smoke-admin";
const ADMIN_PASS: &str = "smoke-admin-pass";

fn config_for(db: &std::path::Path) -> ServerConfig {
    ServerConfig {
        database_path: db.to_string_lossy().into_owned(),
        bind_addr: "127.0.0.1:0".to_string(),
        seed_admin: Some((ADMIN_USER.to_string(), ADMIN_PASS.to_string())),
        auth: AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
        read_pool_size: 2,
        token_purge_interval_secs: 900,
    }
}

async fn stop_server(handle: tokio::task::JoinHandle<()>) {
    handle.abort();
    let _ = handle.await;
}

/// 起服并返回真实地址与句柄（停服走 stop_server）。
async fn start_server(config: &ServerConfig) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let (listener, app) = prepare_server(config)
        .await
        .expect("prepare_server must succeed on temp db");
    let addr = listener.local_addr().expect("listener local addr");
    assert_ne!(addr.port(), 0, "127.0.0.1:0 必须分配到真实临时端口");
    let handle = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .expect("axum serve");
    });
    (addr, handle)
}

/// 发一条原始 HTTP/1.1 请求（`Connection: close`），返回 (状态码, body)。
/// `authorization` 传整行头值（如 `Bearer xx`），便于测无 Bearer 前缀 /
/// 空 token 等线缆形态；不做重试：smoke 测失败即是信号，不靠重试掩盖抖动，
/// 仅连接失败时做一次重连（新建连接非幂等语义之外的安全动作）。
async fn http(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
    authorization: Option<&str>,
) -> (u16, String) {
    let mut last_err = None;
    for _ in 0..2 {
        match http_once(addr, method, path, body, authorization).await {
            Ok(resp) => return resp,
            Err(err) => last_err = Some(err),
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("{method} {path} to {addr} failed: {last_err:?}");
}

async fn http_once(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
    authorization: Option<&str>,
) -> Result<(u16, String), String> {
    let mut stream = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(body) = body {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    if let Some(value) = authorization {
        request.push_str(&format!("Authorization: {value}\r\n"));
    }
    request.push_str("\r\n");
    if let Some(body) = body {
        request.push_str(body);
    }
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => raw.extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
    })
    .await;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let status: u16 = text
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| format!("no status line in {text:?}"))?
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())?;
    let (_headers, body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| format!("no header/body split in {text:?}"))?;
    Ok((status, body.to_string()))
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

/// 极简 JSON 取串（响应为单行紧凑 JSON，足够 smoke 断言）。
fn json_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let start = body.find(&pat)? + pat.len();
    let end = body[start..].find('"')? + start;
    Some(body[start..end].to_string())
}

/// 断言统一错误信封的精确 code（字段顺序无关，仅查 `"error"` 段内的 code）。
fn assert_error_code(body: &str, expected_status: u16, status: u16, expected_code: &str) {
    assert_eq!(status, expected_status, "body: {body}");
    assert_eq!(
        json_str(body, "code").as_deref(),
        Some(expected_code),
        "error envelope code must be exact, body: {body}"
    );
    assert!(
        json_str(body, "message").is_some_and(|m| !m.is_empty()),
        "error envelope must carry non-empty message, body: {body}"
    );
}

async fn login(addr: SocketAddr, username: &str, password: &str) -> (u16, String) {
    let body = format!("{{\"username\":\"{username}\",\"password\":\"{password}\"}}");
    http(addr, "POST", "/api/auth/login", Some(&body), None).await
}

async fn login_token(addr: SocketAddr, username: &str, password: &str) -> String {
    let (status, body) = login(addr, username, password).await;
    assert_eq!(status, 200, "login {username}: {body}");
    let token = json_str(&body, "token").expect("login response must carry token");
    assert!(!token.is_empty(), "token must be non-empty: {body}");
    token
}

/// 主链路：登录 -> 持 token 读 /me 与受保护读 -> 登出 204 -> 同 token 立即失效。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn login_me_logout_revokes_token() {
    let db = temp_db("smoke-flow");
    let (addr, handle) = start_server(&config_for(db.path())).await;

    let (status, body) = login(addr, ADMIN_USER, ADMIN_PASS).await;
    assert_eq!(status, 200, "seeded admin login: {body}");
    let token = json_str(&body, "token").expect("token");
    assert_eq!(json_str(&body, "username").as_deref(), Some(ADMIN_USER));
    assert_eq!(json_str(&body, "role").as_deref(), Some("admin"));
    assert!(
        json_str(&body, "expires_at").is_some_and(|v| !v.is_empty()),
        "expires_at must be present: {body}"
    );

    // 持 token：/me 精确回当前用户，受保护读端点 200。
    let (status, body) = http(addr, "GET", "/api/auth/me", None, Some(&bearer(&token))).await;
    assert_eq!(status, 200, "me with valid token: {body}");
    assert_eq!(json_str(&body, "username").as_deref(), Some(ADMIN_USER));
    assert_eq!(json_str(&body, "role").as_deref(), Some("admin"));

    let (status, _) = http(
        addr,
        "GET",
        "/api/services?limit=10",
        None,
        Some(&bearer(&token)),
    )
    .await;
    assert_eq!(status, 200);

    // 登出：204 空体；之后同 token 访问 /me 与受保护读均 401 unauthorized。
    let (status, body) = http(
        addr,
        "POST",
        "/api/auth/logout",
        None,
        Some(&bearer(&token)),
    )
    .await;
    assert_eq!(status, 204, "logout: {body}");
    assert!(body.trim().is_empty(), "204 must have empty body: {body:?}");

    let (status, body) = http(addr, "GET", "/api/auth/me", None, Some(&bearer(&token))).await;
    assert_error_code(&body, 401, status, "unauthorized");

    let (status, body) = http(
        addr,
        "GET",
        "/api/services?limit=10",
        None,
        Some(&bearer(&token)),
    )
    .await;
    assert_error_code(&body, 401, status, "unauthorized");

    stop_server(handle).await;
}

/// 拒绝矩阵：错密（含不存在用户，统一文案防枚举）、缺头、伪造 token、
/// 无 Bearer 前缀、空 token、损坏 JSON 登录体。全部 401（JSON 损坏为 400），
/// 且错误体精确走 `{"error":{"code","message"}}`。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rejected_credentials_and_malformed_headers_get_error_envelope() {
    let db = temp_db("smoke-reject");
    let (addr, handle) = start_server(&config_for(db.path())).await;

    // 错密与不存在用户：同状态、同 code、同 message（防用户名枚举）。
    let (bad_status, bad_body) = login(addr, ADMIN_USER, "wrong-password").await;
    assert_error_code(&bad_body, 401, bad_status, "unauthorized");
    let (ghost_status, ghost_body) = login(addr, "no-such-user", "whatever-123").await;
    assert_error_code(&ghost_body, 401, ghost_status, "unauthorized");
    assert_eq!(
        json_str(&bad_body, "message"),
        json_str(&ghost_body, "message"),
        "wrong password and unknown user must be indistinguishable"
    );

    // 缺 Authorization 头访问受保护端点。
    let (status, body) = http(addr, "GET", "/api/auth/me", None, None).await;
    assert_error_code(&body, 401, status, "unauthorized");

    // 伪造 token。
    let (status, body) = http(
        addr,
        "GET",
        "/api/auth/me",
        None,
        Some(&bearer("not-a-real-token")),
    )
    .await;
    assert_error_code(&body, 401, status, "unauthorized");

    // 无 Bearer 前缀（裸 token）与仅 scheme 无 token：均不认。
    let token = login_token(addr, ADMIN_USER, ADMIN_PASS).await;
    let (status, body) = http(addr, "GET", "/api/auth/me", None, Some(&token)).await;
    assert_error_code(&body, 401, status, "unauthorized");
    let (status, body) = http(addr, "GET", "/api/auth/me", None, Some("Bearer")).await;
    assert_error_code(&body, 401, status, "unauthorized");

    // 损坏 JSON 登录体：400 invalid_json 信封，而非 500/401 冒充。
    let (status, body) = http(
        addr,
        "POST",
        "/api/auth/login",
        Some("{\"username\":"),
        None,
    )
    .await;
    assert_error_code(&body, 400, status, "invalid_json");

    // 免鉴权端点在鉴权开启时仍可达。
    let (status, body) = http(addr, "GET", "/health", None, None).await;
    assert_eq!(status, 200, "health must stay public: {body}");
    assert_eq!(body.trim(), "{\"status\":\"ok\"}");

    stop_server(handle).await;
}

/// 角色边界：admin 建 viewer -> viewer 可读 /me 与服务列表，
/// 但写业务资源 403 forbidden、管用户 403 forbidden，且登出不要求写权（204）；
/// 反证拒绝不是 token 失效（拒绝后重读 /me 仍 200）。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn viewer_can_read_but_not_write_or_manage_users() {
    let db = temp_db("smoke-roles");
    let (addr, handle) = start_server(&config_for(db.path())).await;

    let admin_token = login_token(addr, ADMIN_USER, ADMIN_PASS).await;

    // admin 建 viewer（201 + 精确字段）。
    let create_body =
        "{\"username\":\"smoke-viewer\",\"password\":\"smoke-viewer-pass\",\"role\":\"viewer\"}";
    let (status, body) = http(
        addr,
        "POST",
        "/api/users",
        Some(create_body),
        Some(&bearer(&admin_token)),
    )
    .await;
    assert_eq!(status, 201, "admin create viewer: {body}");
    assert_eq!(json_str(&body, "username").as_deref(), Some("smoke-viewer"));
    assert_eq!(json_str(&body, "role").as_deref(), Some("viewer"));

    let viewer_token = login_token(addr, "smoke-viewer", "smoke-viewer-pass").await;

    // viewer 读路径通。
    let (status, body) = http(
        addr,
        "GET",
        "/api/auth/me",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_eq!(status, 200, "viewer me: {body}");
    assert_eq!(json_str(&body, "role").as_deref(), Some("viewer"));

    let (status, _) = http(
        addr,
        "GET",
        "/api/services?limit=10",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_eq!(status, 200);

    // viewer 写业务资源 -> 403 forbidden（中间件在 handler 前拦截）。
    let (status, body) = http(
        addr,
        "POST",
        "/api/services",
        Some("{\"name\":\"smoke-svc\"}"),
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_error_code(&body, 403, status, "forbidden");

    // viewer 管用户 -> 403 forbidden。
    let (status, body) = http(
        addr,
        "GET",
        "/api/users?limit=10",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_error_code(&body, 403, status, "forbidden");

    // 拒绝后 token 仍有效（403 不是 401 冒充、token 未被吊销）。
    let (status, _) = http(
        addr,
        "GET",
        "/api/auth/me",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_eq!(status, 200);

    // 登出不要求写权：viewer 登出 204，之后 /me 401。
    let (status, _) = http(
        addr,
        "POST",
        "/api/auth/logout",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_eq!(status, 204);
    let (status, body) = http(
        addr,
        "GET",
        "/api/auth/me",
        None,
        Some(&bearer(&viewer_token)),
    )
    .await;
    assert_error_code(&body, 401, status, "unauthorized");

    stop_server(handle).await;
}
