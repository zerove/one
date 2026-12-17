//! CLI library/binary seam tests (round24-cli): exact-assertion coverage for
//! subcommand/flag paths that never reach the network (validation happens
//! before any API call) plus `--api-base` vs `API_BASE_URL` precedence and
//! binary exit codes / help text.
//!
//! Library seam: `one_cli::api::run_backend` / `parse_route` (same surface
//! `backend_e2e`/`auth_e2e` use). Validation errors are returned before a
//! client call, so a dead base (`127.0.0.1:9`, as in backend_e2e) proves the
//! request was never sent: any regression that contacted the backend would
//! change the message to a transport error. No sleeps/timings anywhere.
//!
//! Binary seam: `CARGO_BIN_EXE_one` subprocess asserts exact stdout/stderr
//! and exit code (`main` maps `Err` to `ExitCode::FAILURE` = 1 and prints
//! `error: {msg}` to stderr). Child env is set per-process, so no global
//! env lock is needed for these cases.

use std::process::Command;
use std::sync::{Mutex, MutexGuard, OnceLock};

use api_server::{create_router, AppState, AuthConfig};
use core_engine::CoreEngine;
use one_cli::api::{parse_route, run_backend, BackendArgs, Route};

const DEAD_BASE: &str = "http://127.0.0.1:9";
const NOT_LOGGED_IN: &str =
    "not logged in; run `one login <username> --password <pw>` (or set ONE_TOKEN)";

fn argv(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

fn backend(base: &str, args: &[&str]) -> BackendArgs {
    BackendArgs {
        api_base: Some(base.to_string()),
        json: false,
        args: argv(args),
    }
}

/// Exact expected `one help` stdout (print_help println! per line).
/// Built with concat! of explicit lines: a `\`-continued literal would
/// strip leading indentation, which the help text relies on.
const EXPECTED_HELP: &str = concat!(
    "one — 全端工程脚手架向导\n",
    "\n",
    "Commands:\n",
    "  one new <crate-name> [--platform desktop,mobile,web] [--db sqlite|postgres|none]\n",
    "       [--with all-primitives|forms-kit|basic] [--client-only] [--template fullstack] [--ui daisyui]\n",
    "  one add <primitive-name>     添加组件 stub 到 src/components\n",
    "  one dev [-- args...]         cargo run\n",
    "  one build [-- args...]       cargo build\n",
    "  one help\n",
    "\n",
    "后端命令（经 api-client 调用服务网格 API，全局旗标 --api-base <url> / --json）：\n",
    "  one login <username> [--password <pw>]   登录并保存 token\n",
    "  one logout / one me                       登出 / 查看当前用户\n",
    "  one users|services|tickets|resources ...  用户/服务/工单/资源管理\n",
    "  one sync <instances>                      工作区同步计数\n",
);

// ---------- library seam: parse_route exact routing ----------

#[test]
fn parse_route_flags_after_subcommand_and_local_passthrough_exact() {
    // Global flags anywhere (even after the subcommand) are stripped for
    // backend routes; the remaining argv is exact.
    match parse_route(argv(&["users", "list", "--json", "--api-base=http://h:1"])) {
        Ok(Route::Backend(back)) => {
            assert_eq!(back.api_base.as_deref(), Some("http://h:1"));
            assert!(back.json);
            assert_eq!(back.args, argv(&["users", "list"]));
        }
        Err(e) => assert_eq!(e, "expected backend route"),
        Ok(Route::Local(_)) => panic!("expected backend route"),
    }
    // Unknown first token stays local (run_local reports it), flags reinjected
    // in normalized `--api-base=<v>` + `--json` form ahead of rest.
    match parse_route(argv(&["--api-base", "http://h:2", "--json", "bogus"])) {
        Ok(Route::Local(rest)) => {
            assert_eq!(rest, argv(&["--api-base=http://h:2", "--json", "bogus"]));
        }
        Err(e) => assert_eq!(e, "expected local route"),
        Ok(Route::Backend(_)) => panic!("expected local route"),
    }
    // Every documented backend group routes to Backend, nothing else does.
    for group in [
        "login",
        "logout",
        "me",
        "users",
        "services",
        "tickets",
        "resources",
        "sync",
    ] {
        assert!(
            matches!(parse_route(argv(&[group])), Ok(Route::Backend(_))),
            "{group} must route backend"
        );
    }
    for local in [
        "new", "add", "dev", "build", "help", "--help", "-h", "bogus",
    ] {
        assert!(
            matches!(parse_route(argv(&[local])), Ok(Route::Local(_))),
            "{local} must stay local"
        );
    }
}

// ---------- library seam: validation errors before any network call ----------

#[test]
fn missing_subcommand_usage_errors_exact() {
    let cases: [(&[&str], &str); 4] = [
        (&["users"], "usage: one users <list|create|delete> ..."),
        (&["services"], "usage: one services <list|get|register> ..."),
        (
            &["tickets"],
            "usage: one tickets <list|create|set-status> ...",
        ),
        (
            &["resources"],
            "usage: one resources <list|get|upsert|delete> ...",
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn unknown_subcommand_errors_exact() {
    let cases: [(&[&str], &str); 4] = [
        (
            &["users", "bogus"],
            "unknown users subcommand 'bogus'; expected list|create|delete",
        ),
        (
            &["services", "bogus"],
            "unknown services subcommand 'bogus'; expected list|get|register",
        ),
        (
            &["tickets", "bogus"],
            "unknown tickets subcommand 'bogus'; expected list|create|set-status",
        ),
        (
            &["resources", "bogus"],
            "unknown resources subcommand 'bogus'; expected list|get|upsert|delete",
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn missing_required_positional_and_flag_usage_exact() {
    let cases: [(&[&str], &str); 10] = [
        (&["login"], "usage: one login <username> [--password <pw>]"),
        (
            &["users", "create"],
            "usage: one users create <username> --password <pw> --role ...",
        ),
        (&["users", "delete"], "usage: one users delete <user-id>"),
        (&["services", "get"], "usage: one services get <service-id>"),
        (
            &["services", "register"],
            "usage: one services register <id> --name <name> ...",
        ),
        (
            &["services", "register", "svc-1"],
            "usage: one services register <id> --name <name> ...",
        ),
        (
            &["tickets", "create"],
            "usage: one tickets create <service-id> --payload <text>",
        ),
        (
            &["tickets", "create", "svc-1"],
            "usage: one tickets create <service-id> --payload <text>",
        ),
        (
            &["tickets", "set-status"],
            "usage: one tickets set-status <ticket-id> <status>",
        ),
        (
            &["tickets", "set-status", "t-1"],
            "usage: one tickets set-status <ticket-id> <status>",
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn resources_and_sync_usage_exact() {
    let cases: [(&[&str], &str); 5] = [
        (
            &["resources", "get"],
            "usage: one resources get <resource-id>",
        ),
        (
            &["resources", "delete"],
            "usage: one resources delete <resource-id>",
        ),
        (
            &["resources", "upsert"],
            "usage: one resources upsert <id> --kind <kind> --data '<json>'",
        ),
        (
            &["resources", "upsert", "r-1", "--kind", "k"],
            "usage: one resources upsert <id> --kind <kind> --data '<json>'",
        ),
        (&["sync"], "usage: one sync <instances>"),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn invalid_enum_and_number_values_exact() {
    let cases: [(&[&str], &str); 8] = [
        (
            &[
                "users",
                "create",
                "bob",
                "--password",
                "pw",
                "--role",
                "root",
            ],
            "unsupported role 'root'; expected admin|operator|viewer",
        ),
        (
            &[
                "services", "register", "s", "--name", "n", "--status", "weird",
            ],
            "unsupported status 'weird'; expected healthy|degraded|down|unknown",
        ),
        (
            &[
                "services",
                "register",
                "s",
                "--name",
                "n",
                "--latency-ms",
                "-3",
            ],
            "invalid --latency-ms '-3'; expected a non-negative integer",
        ),
        (
            &["tickets", "list", "--status", "weird"],
            "unsupported status 'weird'; expected open|in_progress|resolved|closed",
        ),
        (
            &["tickets", "set-status", "t-1", "weird"],
            "unsupported status 'weird'; expected open|in_progress|resolved|closed",
        ),
        (
            &["users", "list", "--limit", "abc"],
            "invalid --limit 'abc'; expected a non-negative integer",
        ),
        (
            &["resources", "list", "--offset=-1"],
            "invalid --offset '-1'; expected a non-negative integer",
        ),
        (
            &["sync", "three"],
            "invalid instances 'three'; expected a non-negative integer",
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn missing_flag_values_exact() {
    // flag_value: a trailing known flag with no following token.
    let cases: [(&[&str], &str); 4] = [
        (
            &["login", "alice", "--password"],
            "--password requires a value",
        ),
        (
            &["users", "create", "bob", "--password"],
            "--password requires a value",
        ),
        (
            &["tickets", "create", "svc-1", "--payload"],
            "--payload requires a value",
        ),
        (&["users", "list", "--limit"], "--limit requires a value"),
    ];
    for (args, expected) in cases {
        assert_eq!(
            run_backend(backend(DEAD_BASE, args)),
            Err(expected.to_string()),
            "args={args:?}"
        );
    }
}

#[test]
fn invalid_resources_data_json_exact_message_shape() {
    // serde_json error text is stable for this input across versions used
    // here; assert the full exact string the CLI builds.
    let err = run_backend(backend(
        DEAD_BASE,
        &[
            "resources",
            "upsert",
            "r-1",
            "--kind",
            "k",
            "--data",
            "not-json",
        ],
    ));
    assert_eq!(
        err,
        Err("invalid --data JSON: expected ident at line 1 column 2".to_string())
    );
    // Valid JSON parses (validation passes) and only then hits the dead base:
    // proves JSON checking precedes the network call, in that order.
    let err = run_backend(backend(
        DEAD_BASE,
        &["resources", "upsert", "r-1", "--kind", "k", "--data", "{}"],
    ));
    assert!(
        matches!(&err, Err(s) if s.starts_with("cannot reach backend (")
            && s.ends_with("; is `one server` running?")),
        "valid JSON must reach transport stage, got: {err:?}"
    );
}

// ---------- env-guarded: need_token guards before network ----------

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
        std::env::set_var("XDG_CONFIG_HOME", "/nonexistent-one-cli-seam-xdg-7c1d");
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

#[test]
fn me_and_logout_without_token_exact_not_logged_in() {
    let _lock = env_lock();
    let _env = EnvGuard::install();
    assert_eq!(
        run_backend(backend(DEAD_BASE, &["me"])),
        Err(NOT_LOGGED_IN.to_string())
    );
    assert_eq!(
        run_backend(backend(DEAD_BASE, &["logout"])),
        Err(NOT_LOGGED_IN.to_string())
    );
    // A whitespace-only ONE_TOKEN counts as logged out (trimmed empty).
    std::env::set_var("ONE_TOKEN", "   ");
    assert_eq!(
        run_backend(backend(DEAD_BASE, &["me"])),
        Err(NOT_LOGGED_IN.to_string())
    );
    std::env::remove_var("ONE_TOKEN");
    // login without username is a usage error even with no token anywhere,
    // and login with username but no password/env is the missing-password
    // error -- both before any network/token-file access. ONE_PASSWORD is
    // removed here but other parallel binaries are separate processes, and
    // within this binary only this test touches ONE_PASSWORD paths via
    // run_backend(login) (the api.rs unit tests live in the lib test
    // binary, a different process).
    std::env::remove_var("ONE_PASSWORD");
    assert_eq!(
        run_backend(backend(DEAD_BASE, &["login", "alice"])),
        Err("missing --password (or set ONE_PASSWORD)".to_string())
    );
}

// ---------- real server: --api-base flag vs API_BASE_URL precedence ----------

async fn start_server() -> Result<(String, tokio::task::AbortHandle), String> {
    let engine = CoreEngine::new(":memory:").map_err(|e| e.to_string())?;
    let state = AppState::with_auth(
        engine,
        AuthConfig {
            enabled: false,
            trusted_proxies: Vec::new(),
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    let handle = tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            create_router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await;
    });
    let abort = handle.abort_handle();
    Ok((format!("http://{addr}"), abort))
}

async fn run_blocking(args: BackendArgs) -> Result<(), String> {
    match tokio::task::spawn_blocking(move || run_backend(args)).await {
        Ok(result) => result,
        Err(e) => Err(format!("spawn_blocking join: {e}")),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)]
async fn api_base_flag_beats_env_and_env_used_without_flag() {
    let _lock = env_lock();
    let _env = EnvGuard::install();
    let (base, abort) = match start_server().await {
        Ok(pair) => pair,
        Err(e) => panic!("start server: {e}"),
    };
    let previous_api_base = std::env::var("API_BASE_URL").ok();
    // Env points at the dead base.
    std::env::set_var("API_BASE_URL", DEAD_BASE);

    // 1. Explicit --api-base (Some(real)) wins over the dead env value.
    let flagged = run_blocking(backend(&base, &["services", "list"])).await;
    assert_eq!(flagged, Ok(()), "flag must beat API_BASE_URL env");

    // 2. No flag (None): ApiConfig::load() reads API_BASE_URL -> dead base
    //    -> transport mapping, proving the env path is actually consulted.
    let unflagged = BackendArgs {
        api_base: None,
        json: false,
        args: argv(&["services", "list"]),
    };
    let err = match run_blocking(unflagged).await {
        Ok(()) => {
            abort.abort();
            panic!("dead env base must fail")
        }
        Err(e) => e,
    };
    assert!(
        err.starts_with("cannot reach backend (") && err.ends_with("; is `one server` running?"),
        "expected connect-failure mapping for dead env base, got: {err}"
    );

    // 3. Env repointed at the real base: unflagged call now succeeds.
    std::env::set_var("API_BASE_URL", &base);
    let unflagged_ok = BackendArgs {
        api_base: None,
        json: false,
        args: argv(&["services", "list"]),
    };
    assert_eq!(run_blocking(unflagged_ok).await, Ok(()));

    match previous_api_base {
        Some(v) => std::env::set_var("API_BASE_URL", v),
        None => std::env::remove_var("API_BASE_URL"),
    }
    abort.abort();
}

// ---------- binary seam: exit codes + exact stdout/stderr ----------

struct BinOutput {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run_one(args: &[&str]) -> Result<BinOutput, String> {
    let output = Command::new(env!("CARGO_BIN_EXE_one"))
        .args(args)
        // Deterministic env per child: no inherited token/password/base.
        .env_remove("ONE_TOKEN")
        .env_remove("ONE_PASSWORD")
        .env_remove("API_BASE_URL")
        .env("XDG_CONFIG_HOME", "/nonexistent-one-cli-seam-xdg-7c1d")
        .output()
        .map_err(|e| e.to_string())?;
    Ok(BinOutput {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).map_err(|e| e.to_string())?,
        stderr: String::from_utf8(output.stderr).map_err(|e| e.to_string())?,
    })
}

#[test]
fn binary_help_exact_stdout_and_zero_exit() -> Result<(), String> {
    for args in [&[][..], &["help"][..], &["--help"][..], &["-h"][..]] {
        let out = run_one(args)?;
        assert_eq!(out.code, Some(0), "args={args:?} stderr={}", out.stderr);
        assert_eq!(out.stdout, EXPECTED_HELP, "args={args:?}");
        assert_eq!(out.stderr, "", "args={args:?}");
    }
    Ok(())
}

#[test]
fn binary_failure_paths_exact_stderr_and_exit_1() -> Result<(), String> {
    let cases: [(&[&str], &str); 8] = [
        (
            &["bogus"],
            "error: unknown command 'bogus'; run `one help`\n",
        ),
        (&["new"], "error: usage: one new <crate-name> [options]\n"),
        (&["add"], "error: usage: one add <primitive-name>\n"),
        (&["--api-base"], "error: --api-base requires a value\n"),
        (
            &["new", "app", "--db", "mysql"],
            "error: unsupported database 'mysql'; expected sqlite, postgres, or none\n",
        ),
        (
            &["new", "app", "--platform", "watchos"],
            "error: unsupported platform 'watchos'; expected desktop, mobile, web\n",
        ),
        (
            &["new", "app", "--bogus"],
            "error: unknown option '--bogus'; run `one help`\n",
        ),
        (
            &["sync", "three"],
            "error: invalid instances 'three'; expected a non-negative integer\n",
        ),
    ];
    for (args, expected_stderr) in cases {
        let out = run_one(args)?;
        assert_eq!(out.code, Some(1), "args={args:?} stdout={}", out.stdout);
        assert_eq!(out.stderr, expected_stderr, "args={args:?}");
        assert_eq!(out.stdout, "", "args={args:?}");
    }
    Ok(())
}

#[test]
fn binary_backend_guards_exact_and_no_token() -> Result<(), String> {
    // me without any token: ExitCode::FAILURE + not-logged-in, never network.
    let out = run_one(&["me"])?;
    assert_eq!(out.code, Some(1));
    assert_eq!(out.stderr, format!("error: {NOT_LOGGED_IN}\n"));
    assert_eq!(out.stdout, "");
    // login usage error through the binary as well.
    let out = run_one(&["login"])?;
    assert_eq!(out.code, Some(1));
    assert_eq!(
        out.stderr,
        "error: usage: one login <username> [--password <pw>]\n"
    );
    Ok(())
}
