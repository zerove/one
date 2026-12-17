//! `run_backend` 真实 HTTP 集成测（round16-clie2e）。
//!
//! 起服：`api_server::create_router(AppState::with_auth(
//! CoreEngine::new(":memory:"), AuthConfig { enabled: false, trusted_proxies: Vec::new() }))`，绑
//! `127.0.0.1:0` 取临时端口，`tokio::spawn(axum::serve(...))`，用例尾
//! `handle.abort()` 释放。禁固定 3000。
//!
//! `run_backend` 内部 `block_on`（api.rs L155-161）自建 current_thread
//! runtime 并 `block_on`，在 `#[tokio::test]` runtime 内直调会嵌套
//! runtime panic，故全部经 `tokio::task::spawn_blocking` 调用（阻塞线程无
//! runtime 上下文，current_thread runtime 可在其上新建）。
//!
//! 覆盖 (api.rs L100-122 分发)：
//! 1. 未知命令 Err 精确消息 "unknown backend command '{other}'; run `one help`"（L120）；
//! 2. 空 args Ok 且打印帮助（L106-109，仅断言 Ok，stdout 无法在进程内捕获）；
//! 3. `services register`（cmd_services L532，子命令名 register、flag --name 等）
//!    往返后再 `services list`（L491）Ok，HttpApiClient 对照断言数据面可见；
//! 4. `tickets create <service-id> --payload TEXT`（cmd_tickets L633-637）
//!    引用已注册 service，Ok + 对照 list_tickets 可见。
//!
//! token/env 隔离：本测不触 login/logout/me/users（需 token 落盘/
//! clear_token，登记于 REPORT），但 `client()`（api.rs L236-242）会读
//! `ONE_TOKEN`/token 文件。起服前用例统一 `remove_var("ONE_TOKEN")` 并把
//! `XDG_CONFIG_HOME` 指向不存在的临时路径，使 `token_path()` 无文件可读、
//! 免鉴权模式（auth disabled 直通，api-server L591-593）下不带 token 亦放行。
//! 多个 #[tokio::test] 并行时 env 串行由静态 Mutex 保证，用例尾恢复。

use std::sync::{Mutex, MutexGuard, OnceLock};

use api_client::HttpApiClient;
use api_server::{create_router, AppState, AuthConfig};
use core_engine::CoreEngine;
use one_cli::api::{run_backend, BackendArgs};

fn env_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct EnvGuard {
    one_token: Option<String>,
    xdg: Option<String>,
}

impl EnvGuard {
    fn install() -> Self {
        let guard = Self {
            one_token: std::env::var("ONE_TOKEN").ok(),
            xdg: std::env::var("XDG_CONFIG_HOME").ok(),
        };
        std::env::remove_var("ONE_TOKEN");
        // 不存在的路径：load_token 读不到文件 -> 无 token（disabled 模式直通）。
        std::env::set_var("XDG_CONFIG_HOME", "/nonexistent-one-cli-e2e-xdg-9f3a");
        guard
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.one_token {
            Some(v) => std::env::set_var("ONE_TOKEN", v),
            None => std::env::remove_var("ONE_TOKEN"),
        }
        match &self.xdg {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }
    }
}

async fn start_server() -> (String, tokio::task::AbortHandle) {
    let engine = CoreEngine::new(":memory:").expect("in-memory engine");
    let state = AppState::with_auth(
        engine,
        AuthConfig {
            enabled: false,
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

/// 在阻塞线程调 `run_backend`（其内部自带 block_on，禁嵌套进测试 runtime）。
async fn run_blocking(args: BackendArgs) -> Result<(), String> {
    tokio::task::spawn_blocking(move || run_backend(args))
        .await
        .expect("spawn_blocking join")
}

#[test]
fn unknown_command_exact_error_message() {
    let err =
        run_backend(backend_args("http://127.0.0.1:9", &["bogus"])).expect_err("未知命令必须 Err");
    assert_eq!(err, "unknown backend command 'bogus'; run `one help`");
}

#[test]
fn empty_args_ok_prints_help() {
    // 仅断言 Ok：help 走 println! 到进程 stdout，进程内无法捕获（REPORT 登记）。
    let result = run_backend(BackendArgs {
        api_base: None,
        json: false,
        args: vec![],
    });
    assert_eq!(result, Ok(()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有，否则其他用例会污染 env
async fn services_register_then_list_roundtrip_via_run_backend() {
    let _lock = env_lock();
    let _env = EnvGuard::install();
    let (base, abort) = start_server().await;

    // cmd_services register (api.rs L532)：register <id> --name N [--category C] ...
    run_blocking(backend_args(
        &base,
        &[
            "services",
            "register",
            "svc-e2e-1",
            "--name",
            "E2E Svc",
            "--category",
            "e2e",
            "--status",
            "healthy",
            "--description",
            "e2e registered service",
            "--platforms",
            "linux",
        ],
    ))
    .await
    .expect("services register via run_backend");

    // cmd_services list (api.rs L491)：stdout 打印，只能断言 Ok。
    run_blocking(backend_args(&base, &["services", "list"]))
        .await
        .expect("services list via run_backend");

    // 数据面对照：直调用同一真实服务断言注册可见。
    let client = HttpApiClient::new(api_client::ApiConfig::new(base.clone()));
    let page = client
        .list_services(Some("e2e"), 50, 0)
        .await
        .expect("HttpApiClient list_services");
    assert!(
        page.items
            .iter()
            .any(|s| s.id == "svc-e2e-1" && s.name == "E2E Svc"),
        "registered service must be visible, got {:?}",
        page.items
    );
    let got = client
        .get_service("svc-e2e-1")
        .await
        .expect("HttpApiClient get_service");
    assert_eq!(got.name, "E2E Svc");

    abort.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // env 锁须跨 await 全程持有，否则其他用例会污染 env
async fn tickets_create_referencing_registered_service_via_run_backend() {
    let _lock = env_lock();
    let _env = EnvGuard::install();
    let (base, abort) = start_server().await;

    run_blocking(backend_args(
        &base,
        &[
            "services",
            "register",
            "svc-e2e-t",
            "--name",
            "Ticket Svc",
            "--category",
            "e2e-ticket",
            "--description",
            "svc for ticket e2e",
            "--platforms",
            "linux",
        ],
    ))
    .await
    .expect("register service prerequisite");

    // cmd_tickets create (api.rs L633-637)：create <service-id> --payload TEXT
    run_blocking(backend_args(
        &base,
        &[
            "tickets",
            "create",
            "svc-e2e-t",
            "--payload",
            "boom happened",
        ],
    ))
    .await
    .expect("tickets create via run_backend");

    run_blocking(backend_args(&base, &["tickets", "list"]))
        .await
        .expect("tickets list via run_backend");

    let client = HttpApiClient::new(api_client::ApiConfig::new(base.clone()));
    let page = client
        .list_tickets(Some("svc-e2e-t"), None, 50, 0)
        .await
        .expect("HttpApiClient list_tickets");
    assert_eq!(page.total, 1, "exactly one ticket for svc-e2e-t");
    assert_eq!(page.items[0].service_id, "svc-e2e-t");
    assert_eq!(page.items[0].payload, "boom happened");

    abort.abort();
}
