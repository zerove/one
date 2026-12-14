//! server 进程内起服集成测（方案 a：真实 `TcpListener` + 原始 HTTP）。
//!
//! 走 `server::prepare_server` 即二进制 `main` 的同一启动路径
//! （建 engine -> seed_admin -> 建路由 -> bind），只把 `bind_addr`
//! 换成 `127.0.0.1:0` 取 OS 临时端口、`database_path` 换成临时文件，
//! 再 `tokio::spawn(axum::serve(...))` 真起服，用 tokio 原生
//! `TcpStream` 发手工 HTTP/1.1 请求断言（不引入新依赖、不动 Cargo.toml）。
//!
//! 覆盖：
//! 1. health 可达且响应体精确 `{"status":"ok"}`；
//! 2. seed_admin 指定用户可登录（token/user/role 精确断言），错密 401；
//! 3. seed_admin 幂等：同一临时库起服两次，第二次不重复建用户、仍可登录；
//! 4. 临时库路径生效：起服后临时 DB 文件存在，且重启后数据（admin）仍在。

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use api_server::AuthConfig;
use server::{prepare_server, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn temp_db_path(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("one-server-it-{tag}-{}-{n}.db", std::process::id()));
    // 清理同名残留（含 WAL/SHM 旁文件），保证每条用例从空库开始。
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    path
}

fn remove_db_files(path: &std::path::Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

fn config_for(db: &std::path::Path, seed: Option<(&str, &str)>) -> ServerConfig {
    ServerConfig {
        database_path: db.to_string_lossy().into_owned(),
        bind_addr: "127.0.0.1:0".to_string(),
        seed_admin: seed.map(|(u, p)| (u.to_string(), p.to_string())),
        auth: AuthConfig { enabled: true },
    }
}

/// 停服：abort 后仅丢句柄不保证任务已退出，SQLite 文件锁可能未释放；
/// 同库重启前必须等 serve 任务真正结束，否则撞 database is locked。
async fn stop_server(handle: tokio::task::JoinHandle<()>) {
    handle.abort();
    let _ = handle.await;
}

/// 停服重启场景下文件锁释放为最终一致，短重试 prepare_server（最多约 2s）。
async fn prepare_with_retry(config: &ServerConfig) -> (tokio::net::TcpListener, axum::Router) {
    let mut last_err = None;
    for _ in 0..20 {
        match prepare_server(config).await {
            Ok(pair) => return pair,
            Err(err) => {
                last_err = Some(err);
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
    panic!("prepare_server after retries: {last_err:?}");
}

/// 起服并返回真实地址与 JoinHandle（停服走 stop_server）。bind 已在 prepare
/// 内完成，无需探活等待。
async fn start_server(config: &ServerConfig) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let (listener, app) = prepare_with_retry(config).await;
    let addr = listener.local_addr().expect("listener local addr");
    assert_ne!(addr.port(), 0, "127.0.0.1:0 必须分配到真实临时端口");
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("axum serve");
    });
    (addr, handle)
}

/// 发一条原始 HTTP/1.1 请求（`Connection: close`），返回 (状态码, 响应头文本, body)。
/// axum/hyper 对该连接回 `content-length` 定长响应，读到 EOF 即完整。
async fn http_request_once(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
    authorization: Option<&str>,
) -> Option<(u16, String, String)> {
    let mut stream = TcpStream::connect(addr).await.ok()?;
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(body) = body {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    if let Some(token) = authorization {
        request.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    request.push_str("\r\n");
    if let Some(body) = body {
        request.push_str(body);
    }
    stream.write_all(request.as_bytes()).await.ok()?;
    // 读到 EOF（Connection: close）即完整响应；超时兜底防止挂起。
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
    if text.is_empty() {
        return None;
    }
    let status: u16 = text.split_whitespace().nth(1)?.parse().ok()?;
    let (headers, body) = text.split_once("\r\n\r\n")?;
    Some((status, headers.to_string(), body.to_string()))
}

/// 连接级重试：极端负载下 hyper 可能拒连/重置连接，GET 与幂等 POST
/// （login 仅签发新 token）重试均安全。重试耗尽才 panic 并带上下文。
async fn http_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
    authorization: Option<&str>,
) -> (u16, String, String) {
    for attempt in 0..5 {
        if let Some(resp) = http_request_once(addr, method, path, body, authorization).await {
            return resp;
        }
        if attempt < 4 {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
    }
    panic!("http_request {method} {path} to {addr} failed after 5 attempts (connect/reset/empty)");
}

/// 极简 JSON 取串：找 `"key":"` 后的值（响应为单行紧凑 JSON，足够断言）。
fn json_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":\"");
    let start = body.find(&pat)? + pat.len();
    let end = body[start..].find('"')? + start;
    Some(body[start..end].to_string())
}

async fn login(addr: SocketAddr, username: &str, password: &str) -> (u16, String, String) {
    let body = format!("{{\"username\":\"{username}\",\"password\":\"{password}\"}}");
    http_request(addr, "POST", "/api/auth/login", Some(&body), None).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn health_reachable_after_prepare_server_startup() {
    let db = temp_db_path("health");
    let (addr, handle) = start_server(&config_for(&db, None)).await;

    let (status, _headers, body) = http_request(addr, "GET", "/health", None, None).await;
    assert_eq!(status, 200);
    assert_eq!(body.trim(), "{\"status\":\"ok\"}");

    stop_server(handle).await;
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_admin_can_login_and_wrong_password_rejected() {
    let db = temp_db_path("login");
    let (addr, handle) = start_server(&config_for(&db, Some(("it-admin", "it-secret-123")))).await;

    let (status, _h, body) = login(addr, "it-admin", "it-secret-123").await;
    assert_eq!(status, 200, "seeded admin login body: {body}");
    let token = json_str(&body, "token").expect("login response must carry token");
    assert!(!token.is_empty(), "token must be non-empty");
    assert_eq!(json_str(&body, "username").as_deref(), Some("it-admin"));
    assert_eq!(json_str(&body, "role").as_deref(), Some("admin"));
    assert!(
        json_str(&body, "expires_at").is_some_and(|v| !v.is_empty()),
        "expires_at must be present and non-empty in {body}"
    );

    // token 可用于受鉴权端点 GET /api/auth/me。
    let (me_status, _h, me_body) =
        http_request(addr, "GET", "/api/auth/me", None, Some(&token)).await;
    assert_eq!(me_status, 200, "me with seeded admin token: {me_body}");
    assert_eq!(json_str(&me_body, "username").as_deref(), Some("it-admin"));
    assert_eq!(json_str(&me_body, "role").as_deref(), Some("admin"));

    // 错密 401（精确状态码，不断言文案以免与统一错误文案漂移耦合）。
    let (bad_status, _h, _b) = login(addr, "it-admin", "wrong-password").await;
    assert_eq!(bad_status, 401);

    // 未带 token 访问受鉴权端点 401。
    let (anon_status, _h, _b) = http_request(addr, "GET", "/api/auth/me", None, None).await;
    assert_eq!(anon_status, 401);

    stop_server(handle).await;
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seed_admin_is_idempotent_across_restarts_on_same_temp_db() {
    let db = temp_db_path("idem");
    let config = config_for(&db, Some(("idem-admin", "idem-secret-123")));

    // 第一次起服：seed 建出 admin 并可登录。
    let (addr1, handle1) = start_server(&config).await;
    let (status1, _h, body1) = login(addr1, "idem-admin", "idem-secret-123").await;
    assert_eq!(status1, 200, "first-boot seeded login: {body1}");
    let id1 = json_str(&body1, "id").expect("login response must carry user id");
    stop_server(handle1).await;

    // 第二次起服（同库同 seed）：幂等，不重复建用户，同一用户仍可登录且 id 不变。
    let (addr2, handle2) = start_server(&config).await;
    let (status2, _h, body2) = login(addr2, "idem-admin", "idem-secret-123").await;
    assert_eq!(status2, 200, "second-boot seeded login: {body2}");
    assert_eq!(
        json_str(&body2, "id").as_deref(),
        Some(id1.as_str()),
        "idempotent seed must keep the same user row"
    );
    assert_eq!(json_str(&body2, "role").as_deref(), Some("admin"));
    stop_server(handle2).await;

    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn temp_database_path_takes_effect_and_persists_across_restarts() {
    let db = temp_db_path("persist");
    assert!(!db.exists(), "temp db must start absent");

    let (addr, handle) = start_server(&config_for(
        &db,
        Some(("persist-admin", "persist-secret-123")),
    ))
    .await;
    let (status, _h, body) = login(addr, "persist-admin", "persist-secret-123").await;
    assert_eq!(status, 200, "login on temp db: {body}");
    stop_server(handle).await;

    // 临时库路径生效：文件已落盘，且重启后不 seed 亦可登录（数据来自该文件）。
    assert!(
        db.exists(),
        "server must create the database at the configured temp path {}",
        db.display()
    );
    let (addr2, handle2) = start_server(&config_for(&db, None)).await;
    let (status2, _h, body2) = login(addr2, "persist-admin", "persist-secret-123").await;
    assert_eq!(
        status2, 200,
        "restart without seed must still see persisted admin: {body2}"
    );
    assert_eq!(
        json_str(&body2, "username").as_deref(),
        Some("persist-admin")
    );
    stop_server(handle2).await;

    remove_db_files(&db);
}

// ---- round21: prepare_server 配置边界 ----

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_bind_addr_fails_prepare() {
    let db = temp_db_path("badbind");
    let mut cfg = config_for(&db, None);
    cfg.bind_addr = "999.999.999.999:99999".to_string();
    assert!(
        prepare_server(&cfg).await.is_err(),
        "invalid bind addr must error"
    );
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn database_path_in_missing_dir_fails_prepare() {
    // 父目录不存在：CoreEngine::new 建库应报错而非静默成功（prepare 返回 Err）。
    let db = std::env::temp_dir().join(format!(
        "one-server-it-missing-dir-{}/no.db",
        std::process::id()
    ));
    let cfg = config_for(&db, None);
    assert!(
        prepare_server(&cfg).await.is_err(),
        "db in missing dir must error"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn second_bind_on_same_port_fails() {
    let db = temp_db_path("sameport");
    let (addr, handle) = start_server(&config_for(&db, None)).await;
    let mut cfg2 = config_for(&db, None);
    cfg2.bind_addr = addr.to_string();
    // 端口已被占用（addr 已 bind），第二次 bind 必失败（不走重试助手）。
    assert!(
        prepare_server(&cfg2).await.is_err(),
        "occupied port must error"
    );
    stop_server(handle).await;
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auth_disabled_allows_anonymous_me_and_protected_read() {
    let db = temp_db_path("noauth");
    let mut cfg = config_for(&db, None);
    cfg.auth = AuthConfig { enabled: false };
    let (addr, handle) = start_server(&cfg).await;
    // 无 token 读受保护端点：鉴权关闭全部放行。
    let (status, _h, body) = http_request(addr, "GET", "/api/auth/me", None, None).await;
    assert_eq!(status, 200, "anonymous me when auth disabled: {body}");
    assert_eq!(json_str(&body, "username").as_deref(), Some(""));
    let (status2, _h2, _b2) = http_request(addr, "GET", "/api/services?limit=10", None, None).await;
    assert_eq!(status2, 200);
    stop_server(handle).await;
    remove_db_files(&db);
}
