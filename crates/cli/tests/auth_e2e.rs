//! 鉴权全链路集成测（auth_e2e）：开启鉴权的真实服务 + CLI login/logout/me。
//!
//! 起服：`AppState::with_auth(engine, AuthConfig { enabled: true, trusted_proxies: Vec::new() })`，engine
//! 起服前经 `seed_admin`（admin）与 `create_user`（viewer）植入用户，绑
//! `127.0.0.1:0`。`run_backend` 内部自带 `block_on`，全部经
//! `spawn_blocking` 调用（同 backend_e2e 模式）。
//!
//! token/env 隔离：静态 `Mutex` 跨 await 全程持有；`EnvGuard` 保存并恢复
//! `ONE_TOKEN` / `ONE_PASSWORD` / `XDG_CONFIG_HOME`，XDG 指向每用例独立
//! 临时目录，token 文件只落该目录（`$XDG/one/token`）。
//!
//! 断言面：CLI 层精确 Err 文案（need_token / map_err 的 401 与 403 分支）
//! + 数据面 `HttpApiClient` 精确 `ApiError::Status { status, code, .. }`。

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

use api_client::{ApiConfig, ApiError, HttpApiClient};
use api_server::{create_router, AppState, AuthConfig};
use core_engine::CoreEngine;
use one_cli::api::{run_backend, token_path, BackendArgs};
use shared_types::{CreateUserRequest, Role, ServiceItem, ServiceStatus};

const ADMIN_USER: &str = "root";
const ADMIN_PASS: &str = "password123";
const VIEWER_USER: &str = "vince";
const VIEWER_PASS: &str = "password123";
const NOT_LOGGED_IN: &str =
    "not logged in; run `one login <username> --password <pw>` (or set ONE_TOKEN)";

fn env_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct EnvGuard {
    one_token: Option<String>,
    one_password: Option<String>,
    xdg: Option<String>,
    xdg_dir: PathBuf,
}

impl EnvGuard {
    fn install(tag: &str) -> Self {
        let guard = Self {
            one_token: std::env::var("ONE_TOKEN").ok(),
            one_password: std::env::var("ONE_PASSWORD").ok(),
            xdg: std::env::var("XDG_CONFIG_HOME").ok(),
            xdg_dir: std::env::temp_dir().join(format!(
                "one-cli-auth-e2e-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock after epoch")
                    .as_nanos()
            )),
        };
        std::env::remove_var("ONE_TOKEN");
        std::env::remove_var("ONE_PASSWORD");
        std::env::set_var("XDG_CONFIG_HOME", &guard.xdg_dir);
        guard
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.one_token {
            Some(v) => std::env::set_var("ONE_TOKEN", v),
            None => std::env::remove_var("ONE_TOKEN"),
        }
        match &self.one_password {
            Some(v) => std::env::set_var("ONE_PASSWORD", v),
            None => std::env::remove_var("ONE_PASSWORD"),
        }
        match &self.xdg {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }
        let _ = std::fs::remove_dir_all(&self.xdg_dir);
    }
}

fn seeded_engine(with_viewer: bool) -> CoreEngine {
    let mut engine = CoreEngine::new(":memory:").expect("in-memory engine");
    assert!(
        engine
            .seed_admin(ADMIN_USER, ADMIN_PASS)
            .expect("seed admin"),
        "fresh engine must newly seed admin"
    );
    if with_viewer {
        engine
            .create_user(&CreateUserRequest {
                username: VIEWER_USER.to_string(),
                password: VIEWER_PASS.to_string(),
                role: Role::Viewer,
            })
            .expect("seed viewer");
    }
    engine
}

async fn start_auth_server(with_viewer: bool) -> (String, tokio::task::AbortHandle) {
    let state = AppState::with_auth(
        seeded_engine(with_viewer),
        AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind 127.0.0.1:0");
    let addr = listener.local_addr().expect("local addr");
    let handle = tokio::spawn(async move {
        axum::serve(
            listener,
            create_router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .expect("axum serve");
    });
    let abort = handle.abort_handle();
    (format!("http://{addr}"), abort)
}

fn backend_args(base: &str, args: &[&str]) -> BackendArgs {
    BackendArgs {
        api_base: Some(base.to_string()),
        json: false,
        args: args.iter().map(|s| (*s).to_string()).collect(),
    }
}

async fn run_blocking(args: BackendArgs) -> Result<(), String> {
    tokio::task::spawn_blocking(move || run_backend(args))
        .await
        .expect("spawn_blocking join")
}

fn token_file() -> PathBuf {
    token_path().expect("XDG_CONFIG_HOME set by EnvGuard")
}

fn saved_token() -> String {
    let text = std::fs::read_to_string(token_file()).expect("token file after login");
    let token = text.trim().to_string();
    assert!(!token.is_empty(), "saved token must be non-empty");
    assert_ne!(
        token, ADMIN_PASS,
        "token file must never contain the password"
    );
    token
}

fn status_err(err: &ApiError) -> (u16, Option<String>) {
    match err {
        ApiError::Status { status, code, .. } => (*status, code.clone()),
        other => panic!("expected ApiError::Status, got {other:?}"),
    }
}

fn sample_service(id: &str) -> ServiceItem {
    ServiceItem {
        id: id.to_string(),
        name: "Auth E2E Svc".to_string(),
        category: "e2e-auth".to_string(),
        platforms: vec!["linux".to_string()],
        status: ServiceStatus::Healthy,
        latency_ms: 1,
        description: "auth e2e service".to_string(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有，否则其他用例会污染 env
async fn auth_login_saves_token_then_me_and_protected_read_succeed() {
    let _lock = env_lock();
    let _env = EnvGuard::install("login-me");
    let (base, abort) = start_auth_server(false).await;

    // 未登录: me 在发请求前即被 need_token 拦截, 精确文案。
    let err = run_blocking(backend_args(&base, &["me"]))
        .await
        .expect_err("me without login must fail");
    assert_eq!(err, NOT_LOGGED_IN);
    assert!(!token_file().exists(), "no token file before login");

    // login: 密码经 --password flag, 成功后 token 落盘。
    run_blocking(backend_args(
        &base,
        &["login", ADMIN_USER, "--password", ADMIN_PASS],
    ))
    .await
    .expect("login via run_backend");
    let token = saved_token();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(token_file())
            .expect("token metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "token file must be 0600, got {mode:o}");
    }

    // 带 token 调受保护端点 /me: CLI 层 Ok。
    run_blocking(backend_args(&base, &["me"]))
        .await
        .expect("me with saved token via run_backend");

    // 数据面对照: 同一 token 直调 me 精确身份, list_services 精确空页。
    let client = HttpApiClient::new(ApiConfig::new(base.clone())).with_token(token.clone());
    let me = client.me().await.expect("HttpApiClient me with token");
    assert_eq!(me.username, ADMIN_USER);
    assert_eq!(me.role, Role::Admin);
    assert!(!me.id.is_empty(), "admin id must be server-assigned");
    let page = client
        .list_services(None, 50, 0)
        .await
        .expect("HttpApiClient list_services with token");
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty(), "fresh engine has no services");

    abort.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有
async fn auth_missing_and_garbage_token_get_exact_401() {
    let _lock = env_lock();
    let _env = EnvGuard::install("no-token-401");
    let (base, abort) = start_auth_server(false).await;
    let anon = HttpApiClient::new(ApiConfig::new(base.clone()));

    // 无 token: /me 与受保护读端点均精确 401 unauthorized。
    let err = anon.me().await.expect_err("me without token must 401");
    assert_eq!(status_err(&err), (401, Some("unauthorized".to_string())));
    assert!(err.is_unauthorized());
    let err = anon
        .list_services(None, 50, 0)
        .await
        .expect_err("list_services without token must 401");
    assert_eq!(status_err(&err), (401, Some("unauthorized".to_string())));

    // CLI 层无 token: me/logout 在 need_token 处精确拦截, 不发请求。
    assert_eq!(
        run_blocking(backend_args(&base, &["me"])).await,
        Err(NOT_LOGGED_IN.to_string())
    );
    assert_eq!(
        run_blocking(backend_args(&base, &["logout"])).await,
        Err(NOT_LOGGED_IN.to_string())
    );

    // 垃圾 token (非登录所得): 服务端同样精确 401, 非放行或 500。
    let bogus = HttpApiClient::new(ApiConfig::new(base.clone())).with_token("not-a-real-token");
    let err = bogus
        .me()
        .await
        .expect_err("me with garbage token must 401");
    assert_eq!(status_err(&err), (401, Some("unauthorized".to_string())));

    abort.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有
async fn auth_logout_clears_local_token_and_invalidates_it_server_side() {
    let _lock = env_lock();
    let _env = EnvGuard::install("logout");
    let (base, abort) = start_auth_server(false).await;

    run_blocking(backend_args(
        &base,
        &["login", ADMIN_USER, "--password", ADMIN_PASS],
    ))
    .await
    .expect("login via run_backend");
    let old_token = saved_token();

    // logout 后本地 token 文件必须消失。
    run_blocking(backend_args(&base, &["logout"]))
        .await
        .expect("logout via run_backend");
    assert!(!token_file().exists(), "logout must remove the token file");

    // CLI 再调 me: 回到 not-logged-in 精确文案。
    assert_eq!(
        run_blocking(backend_args(&base, &["me"])).await,
        Err(NOT_LOGGED_IN.to_string())
    );

    // 旧 token 在服务端也已失效 (非仅删本地文件): 直调精确 401。
    let stale = HttpApiClient::new(ApiConfig::new(base.clone())).with_token(old_token);
    let err = stale
        .me()
        .await
        .expect_err("old token after logout must 401");
    assert_eq!(status_err(&err), (401, Some("unauthorized".to_string())));

    // 重新 login 可恢复: 新 token 与旧 token 不同且 me 精确为 admin。
    run_blocking(backend_args(
        &base,
        &["login", ADMIN_USER, "--password", ADMIN_PASS],
    ))
    .await
    .expect("re-login via run_backend");
    let fresh = saved_token();
    let client = HttpApiClient::new(ApiConfig::new(base.clone())).with_token(fresh);
    let me = client.me().await.expect("me after re-login");
    assert_eq!(me.username, ADMIN_USER);
    assert_eq!(me.role, Role::Admin);

    abort.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有
async fn auth_viewer_reads_but_write_is_exact_403_and_admin_write_succeeds() {
    let _lock = env_lock();
    let _env = EnvGuard::install("viewer");
    let (base, abort) = start_auth_server(true).await;

    // viewer 经 CLI login, me 精确为 viewer。
    run_blocking(backend_args(
        &base,
        &["login", VIEWER_USER, "--password", VIEWER_PASS],
    ))
    .await
    .expect("viewer login via run_backend");
    let viewer_token = saved_token();

    let viewer = HttpApiClient::new(ApiConfig::new(base.clone())).with_token(viewer_token.clone());
    let me = viewer.me().await.expect("viewer me");
    assert_eq!(me.username, VIEWER_USER);
    assert_eq!(me.role, Role::Viewer);

    // viewer 读 Ok: 精确空页。
    let page = viewer
        .list_services(None, 50, 0)
        .await
        .expect("viewer list_services read must succeed");
    assert_eq!(page.total, 0);

    // viewer 写 (register_service): 精确 403 forbidden。
    let item = sample_service("svc-viewer-write");
    let err = viewer
        .register_service(&item)
        .await
        .expect_err("viewer write must be forbidden");
    assert_eq!(status_err(&err), (403, Some("forbidden".to_string())));
    assert!(err.is_forbidden());

    // CLI 层同路径: services register 精确落在 map_err 的 403 提示分支,
    // 且被拒写入不得落库 (随后 admin list 应无此 id)。
    let cli_err = run_blocking(backend_args(
        &base,
        &[
            "services",
            "register",
            "svc-viewer-write",
            "--name",
            "Viewer Write",
            "--category",
            "e2e-auth",
            "--platforms",
            "linux",
        ],
    ))
    .await
    .expect_err("viewer services register via CLI must fail");
    assert!(
        cli_err.starts_with("forbidden (") && cli_err.contains("403"),
        "expected forbidden/403 CLI mapping, got: {cli_err}"
    );
    assert!(
        cli_err.ends_with("this command needs an administrator account"),
        "expected exact forbidden hint suffix, got: {cli_err}"
    );

    // admin 对照: login 覆盖 token 文件后, 同资源写成功且读可见。
    run_blocking(backend_args(
        &base,
        &["login", ADMIN_USER, "--password", ADMIN_PASS],
    ))
    .await
    .expect("admin login via run_backend");
    let admin_token = saved_token();
    assert_ne!(
        admin_token, viewer_token,
        "admin and viewer tokens must differ"
    );
    let admin = HttpApiClient::new(ApiConfig::new(base.clone())).with_token(admin_token);
    let outcome = admin
        .register_service(&item)
        .await
        .expect("admin write must succeed");
    assert!(outcome.created, "first admin register must be a creation");
    assert_eq!(outcome.value.id, "svc-viewer-write");
    assert_eq!(outcome.value.name, "Auth E2E Svc");

    // viewer 旧 token 仍有效且可读到 admin 写入 (授权与登录态分离), 精确 1 条。
    let page = viewer
        .list_services(Some("e2e-auth"), 50, 0)
        .await
        .expect("viewer reads admin-written service");
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, "svc-viewer-write");

    abort.abort();
}
