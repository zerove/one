//! server config/startup boundary tests (in-process prepare_server).
//!
//! # main.rs uncovered registry (~52 lines)
//!
//! | main.rs branch | status | reason |
//! | tracing init + EnvFilter fallback | untestable | one-shot global init, no return value; re-init panics. Needs seam. |
//! | prepare/serve `?` error propagation | indirectly covered | lib Err asserted; main->Result printing/exit is runtime convention. |
//! | with_graceful_shutdown assembly | covered by 1 SIGTERM subprocess test below | unix-only. |
//! | ctrl_c branch | registered uncovered | isomorphic to SIGTERM branch in select; SIGINT test would duplicate and also need kill. |
//! | unix signal install-failure warn+pending | untestable | cannot deterministically force SignalKind::terminate() failure in-process. |
//! | non-unix terminate=pending | untestable | cfg excluded on linux CI. |
//! | shutdown/listening info log lines | not asserted | logs are not business state; capturing global tracing subscriber needs seam and races parallel tests. |
use api_server::AuthConfig;
use server::{prepare_server, ServerConfig};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
static COUNTER: AtomicU32 = AtomicU32::new(0);
fn temp_db_path(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "one-server-boundary-{tag}-{}-{n}.db",
        std::process::id()
    ));
    remove_db_files(&path);
    path
}
fn remove_db_files(path: &std::path::Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ =
            std::fs::remove_file(format!("{suffix}{}", path.display()).replace("{suffix}", suffix));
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
async fn start_server(config: &ServerConfig) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let (listener, app) = prepare_server(config).await.expect("prepare_server");
    let addr = listener.local_addr().expect("local addr");
    assert_ne!(addr.port(), 0);
    let handle = tokio::spawn(async move { axum::serve(listener, app).await.expect("axum serve") });
    (addr, handle)
}
async fn stop_server(handle: tokio::task::JoinHandle<()>) {
    handle.abort();
    let _ = handle.await;
}
async fn read_response(stream: &mut TcpStream) -> Option<String> {
    let mut raw = Vec::new();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    raw.extend_from_slice(&buf[..n]);
                    // Content-Length response: returning to close is graceful.
                    let text = String::from_utf8_lossy(&raw);
                    if let Some((_h, b)) = text.split_once("\r\n\r\n") {
                        // content-length may be absent on some responses; when
                        // present and satisfied we can stop without waiting EOF.
                        let clen = text.lines().find_map(|l| {
                            let low = l.to_ascii_lowercase();
                            low.strip_prefix("content-length:")
                                .map(|v| v.trim().to_string())
                        });
                        if let Some(cl) = clen.and_then(|v| v.parse::<usize>().ok()) {
                            if b.len() >= cl {
                                break;
                            }
                        }
                    }
                }
            }
        }
    })
    .await;
    if raw.is_empty() {
        None
    } else {
        Some(String::from_utf8_lossy(&raw).into_owned())
    }
}
async fn http_get_status(addr: SocketAddr, path: &str) -> u16 {
    for attempt in 0..5u32 {
        if let Ok(mut stream) = TcpStream::connect(addr).await {
            let req = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
            if stream.write_all(req.as_bytes()).await.is_ok() {
                if let Some(text) = read_response(&mut stream).await {
                    if let Some(code) = text.split_whitespace().nth(1).and_then(|s| s.parse().ok())
                    {
                        return code;
                    }
                }
            }
        }
        if attempt < 4 {
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        }
    }
    panic!("GET {path} to {addr} failed after retries")
}
async fn login_status_and_body(addr: SocketAddr, username: &str, password: &str) -> (u16, String) {
    let body = format!("{{\"username\":\"{username}\",\"password\":\"{password}\"}}");
    for attempt in 0..5u32 {
        if let Ok(mut stream) = TcpStream::connect(addr).await {
            let req = format!("POST /api/auth/login HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len());
            if stream.write_all(req.as_bytes()).await.is_ok() {
                if let Some(text) = read_response(&mut stream).await {
                    if let Some(code) = text.split_whitespace().nth(1).and_then(|s| s.parse().ok())
                    {
                        let b = text
                            .split_once("\r\n\r\n")
                            .map(|(_, x)| x.to_string())
                            .unwrap_or_default();
                        return (code, b);
                    }
                }
            }
        }
        if attempt < 4 {
            tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        }
    }
    panic!("login {username} to {addr} failed after retries")
}
static ENV_LOCK: Mutex<()> = Mutex::new(());
fn lock_env() -> MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner())
}
struct EnvGuard {
    vars: Vec<(&'static str, Option<std::ffi::OsString>)>,
}
impl EnvGuard {
    fn new(keys: &[&'static str]) -> Self {
        Self {
            vars: keys.iter().map(|k| (*k, std::env::var_os(k))).collect(),
        }
    }
}
impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, saved) in &self.vars {
            match saved {
                Some(v) => std::env::set_var(key, v),
                None => std::env::remove_var(key),
            }
        }
    }
}
const ALL_KEYS: [&str; 5] = [
    "SEED_ADMIN_USERNAME",
    "SEED_ADMIN_PASSWORD",
    "DATABASE_PATH",
    "BIND_ADDR",
    "AUTH_ENABLED",
];
#[test]
fn auth_enabled_only_exact_zero_disables() {
    let _lock = lock_env();
    let _guard = EnvGuard::new(&["AUTH_ENABLED"]);
    let long_zero = "0".repeat(10_000);
    for val in [
        "1",
        "true",
        "TRUE",
        "yes",
        "on",
        "0 ",
        "0\t",
        "0\n",
        "-0",
        "00",
        "0.0",
        long_zero.as_str(),
    ] {
        std::env::set_var("AUTH_ENABLED", val);
        assert!(
            ServerConfig::from_env().auth.enabled,
            "AUTH_ENABLED must stay enabled unless exact 0"
        );
    }
    std::env::set_var("AUTH_ENABLED", "0");
    assert!(!ServerConfig::from_env().auth.enabled);
    std::env::remove_var("AUTH_ENABLED");
    assert!(ServerConfig::from_env().auth.enabled);
}
#[cfg(unix)]
#[test]
fn auth_enabled_non_utf8_value_stays_enabled() {
    use std::os::unix::ffi::OsStringExt;
    let _lock = lock_env();
    let _guard = EnvGuard::new(&["AUTH_ENABLED"]);
    std::env::set_var(
        "AUTH_ENABLED",
        std::ffi::OsString::from_vec(vec![0xff, 0xfe]),
    );
    assert!(ServerConfig::from_env().auth.enabled);
}
#[test]
fn from_env_seed_blank_variants_and_verbatim_long_special() {
    let _lock = lock_env();
    let _guard = EnvGuard::new(&ALL_KEYS);
    let u = "SEED_ADMIN_USERNAME";
    let p = "SEED_ADMIN_PASSWORD";
    for blank in ["\t", "\n", " \t\n ", "\u{a0}", "\u{2003}"] {
        std::env::set_var(u, blank);
        std::env::set_var(p, "whatever-password");
        assert_eq!(
            ServerConfig::from_env().seed_admin,
            None,
            "blank username must not seed"
        );
    }
    let long_user = format!(" {}@x y! ", "a".repeat(5_000));
    let long_pw = "pw-long-".repeat(500);
    std::env::set_var(u, &long_user);
    std::env::set_var(p, &long_pw);
    assert_eq!(
        ServerConfig::from_env().seed_admin,
        Some((long_user, long_pw))
    );
    std::env::set_var(u, "  spaced  ");
    std::env::set_var(p, "\t ");
    assert_eq!(
        ServerConfig::from_env().seed_admin,
        Some(("  spaced  ".to_string(), "\t ".to_string()))
    );
}
#[test]
fn from_env_db_and_bind_verbatim_whitespace_long_special() {
    let _lock = lock_env();
    let _guard = EnvGuard::new(&["DATABASE_PATH", "BIND_ADDR"]);
    let long_db = "x".repeat(4_096);
    let cases: Vec<(&str, &str)> = vec![
        ("  ", " 127.0.0.1:0 "),
        ("dir with spaces/a:b*c?.db", "[::1]:0"),
        (long_db.as_str(), "999.999.999.999:99999"),
    ];
    for (db, bind) in cases {
        std::env::set_var("DATABASE_PATH", db);
        std::env::set_var("BIND_ADDR", bind);
        let cfg = ServerConfig::from_env();
        assert_eq!(cfg.database_path, db);
        assert_eq!(cfg.bind_addr, bind);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_invalid_username_or_password_fails() {
    let long_user = "a".repeat(65);
    let long_pw = "p".repeat(129);
    let cases: Vec<(&str, &str)> = vec![
        ("ok-user", "short7!"),
        ("ok-user", long_pw.as_str()),
        ("ab", "password-ok"),
        (long_user.as_str(), "password-ok"),
        ("bad user", "password-ok"),
        ("user@host", "password-ok"),
        ("   ", "password-ok"),
        ("ok-user", ""),
    ];
    for (u, pw) in cases {
        let db = temp_db_path("seedbad");
        let cfg = config_for(&db, Some((u, pw)));
        assert!(
            prepare_server(&cfg).await.is_err(),
            "seed must fail prepare"
        );
        remove_db_files(&db);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_boundary_lengths_can_login() {
    let user64 = "u".repeat(64);
    let pw128 = "p".repeat(128);
    let cases: Vec<(&str, &str, &str)> = vec![
        ("seedmin", "abc", "12345678"),
        ("seedmax", user64.as_str(), pw128.as_str()),
    ];
    for (tag, u, pw) in cases {
        let db = temp_db_path(tag);
        let (addr, handle) = start_server(&config_for(&db, Some((u, pw)))).await;
        let (status, body) = login_status_and_body(addr, u, pw).await;
        assert_eq!(status, 200, "boundary login {tag}: {body}");
        assert!(
            body.contains(&format!("\"username\":\"{u}\"")),
            "body: {body}"
        );
        stop_server(handle).await;
        remove_db_files(&db);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_username_is_trimmed_before_storage() {
    let db = temp_db_path("trimseed");
    let (addr, handle) = start_server(&config_for(
        &db,
        Some(("  trim-admin  ", "trim-secret-123")),
    ))
    .await;
    let (status, body) = login_status_and_body(addr, "trim-admin", "trim-secret-123").await;
    assert_eq!(status, 200, "trimmed login: {body}");
    assert!(
        body.contains("\"username\":\"trim-admin\""),
        "stored trimmed: {body}"
    );
    let (status2, _) = login_status_and_body(addr, "  trim-admin  ", "trim-secret-123").await;
    assert_eq!(status2, 200);
    stop_server(handle).await;
    remove_db_files(&db);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_repeated_same_db_idempotent_and_password_not_overwritten() {
    let db = temp_db_path("idem2");
    let cfg1 = config_for(&db, Some(("idem2-admin", "first-secret-123")));
    let (l1, _) = prepare_server(&cfg1).await.expect("first");
    drop(l1);
    let (l2, _) = prepare_server(&cfg1).await.expect("second same seed");
    drop(l2);
    let cfg2 = config_for(&db, Some(("idem2-admin", "second-secret-456")));
    let (l3, _) = prepare_server(&cfg2).await.expect("diff pw same user");
    drop(l3);
    let (l4, _) = prepare_server(&config_for(&db, None))
        .await
        .expect("no seed");
    drop(l4);
    let (addr, handle) = start_server(&config_for(&db, None)).await;
    let (old, _) = login_status_and_body(addr, "idem2-admin", "first-secret-123").await;
    assert_eq!(old, 200);
    let (new_pw, _) = login_status_and_body(addr, "idem2-admin", "second-secret-456").await;
    assert_eq!(new_pw, 401);
    stop_server(handle).await;
    remove_db_files(&db);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_invalid_bind_addr_variants_fail() {
    for bind in [
        "",
        "   ",
        " 127.0.0.1:0 ",
        "127.0.0.1",
        "127.0.0.1:",
        "127.0.0.1:abc",
        "127.0.0.1:-1",
        "127.0.0.1:65536",
        "256.0.0.1:80",
        "not-an-addr",
    ] {
        let db = temp_db_path("badbind2");
        let mut cfg = config_for(&db, None);
        cfg.bind_addr = bind.to_string();
        assert!(
            prepare_server(&cfg).await.is_err(),
            "bind_addr={bind:?} must fail"
        );
        remove_db_files(&db);
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_database_path_is_directory_fails() {
    let mut cfg = config_for(&std::env::temp_dir(), None);
    cfg.database_path = std::env::temp_dir().to_string_lossy().into_owned();
    assert!(prepare_server(&cfg).await.is_err());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_database_in_readonly_dir_fails() {
    if current_euid() == Some(0) {
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("one-server-rodir-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create ro dir");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).expect("chmod");
    let db = dir.join("no.db");
    let cfg = config_for(&db, None);
    let result = prepare_server(&cfg).await;
    let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
    assert!(result.is_err(), "readonly dir db must error");
    remove_db_files(&db);
    let _ = std::fs::remove_dir(&dir);
}
#[cfg(unix)]
fn current_euid() -> Option<u32> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().nth(1)?.parse().ok();
        }
    }
    None
}
#[cfg(not(unix))]
fn current_euid() -> Option<u32> {
    None
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn from_env_truthy_auth_variant_still_requires_token() {
    let db = temp_db_path("truthy");
    let cfg = {
        let _lock = lock_env();
        let _guard = EnvGuard::new(&ALL_KEYS);
        std::env::set_var("AUTH_ENABLED", "00");
        std::env::remove_var("SEED_ADMIN_USERNAME");
        std::env::remove_var("SEED_ADMIN_PASSWORD");
        let mut c = ServerConfig::from_env();
        c.database_path = db.to_string_lossy().into_owned();
        c.bind_addr = "127.0.0.1:0".to_string();
        c
    };
    assert!(cfg.auth.enabled);
    let (addr, handle) = start_server(&cfg).await;
    assert_eq!(http_get_status(addr, "/api/auth/me").await, 401);
    assert_eq!(http_get_status(addr, "/health").await, 200);
    stop_server(handle).await;
    remove_db_files(&db);
}
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sigterm_graceful_shutdown_releases_port() {
    use std::process::Stdio;
    let db = temp_db_path("sigterm");
    let probe = std::net::TcpListener::bind("127.0.0.1:0").expect("probe");
    let port = probe.local_addr().expect("probe addr").port();
    drop(probe);
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_server"))
        .env("DATABASE_PATH", &db)
        .env("BIND_ADDR", addr.to_string())
        .env("AUTH_ENABLED", "0")
        .env_remove("SEED_ADMIN_USERNAME")
        .env_remove("SEED_ADMIN_PASSWORD")
        .env("RUST_LOG", "info")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn server binary");
    let pid = child.id();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        if TcpStream::connect(addr).await.is_ok() {
            break;
        }
        if let Some(status) = child.try_wait().expect("try_wait") {
            panic!("server exited early {status}");
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "server did not listen in 15s"
        );
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(http_get_status(addr, "/health").await, 200);
    let kill = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("kill");
    assert!(kill.success());
    let waited = tokio::time::timeout(std::time::Duration::from_secs(15), async {
        loop {
            if let Some(s) = child.try_wait().expect("try_wait after SIGTERM") {
                return s;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    })
    .await;
    let status = match waited {
        Ok(s) => s,
        Err(_) => {
            let _ = child.kill();
            panic!("no exit in 15s after SIGTERM");
        }
    };
    assert!(status.success(), "graceful exit must succeed, got {status}");
    assert!(
        std::net::TcpListener::bind(addr).is_ok(),
        "port must be released"
    );
    remove_db_files(&db);
}
