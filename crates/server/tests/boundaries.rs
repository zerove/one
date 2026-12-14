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
fn from_env_db_and_bind_trimmed_whitespace_long_special() {
    let _lock = lock_env();
    let _guard = EnvGuard::new(&["DATABASE_PATH", "BIND_ADDR"]);
    let long_db = "x".repeat(4_096);
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        ("  ", " 127.0.0.1:0 ", "", "127.0.0.1:0"),
        (
            "dir with spaces/a:b*c?.db",
            "[::1]:0",
            "dir with spaces/a:b*c?.db",
            "[::1]:0",
        ),
        (
            long_db.as_str(),
            "999.999.999.999:99999",
            long_db.as_str(),
            "999.999.999.999:99999",
        ),
        (
            "  padded.db  ",
            "\t127.0.0.1:0\n",
            "padded.db",
            "127.0.0.1:0",
        ),
    ];
    for (db, bind, expected_db, expected_bind) in cases {
        std::env::set_var("DATABASE_PATH", db);
        std::env::set_var("BIND_ADDR", bind);
        let cfg = ServerConfig::from_env();
        assert_eq!(cfg.database_path, expected_db);
        assert_eq!(cfg.bind_addr, expected_bind);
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
fn sigterm_log_tail(log_path: &std::path::Path) -> String {
    match std::fs::read_to_string(log_path) {
        Ok(content) => {
            let lines: Vec<&str> = content.lines().collect();
            let start = lines.len().saturating_sub(20);
            if lines.is_empty() {
                format!("<empty log at {}>", log_path.display())
            } else {
                format!(
                    "last {} of {} lines from {}:\n{}",
                    lines.len() - start,
                    lines.len(),
                    log_path.display(),
                    lines[start..].join("\n")
                )
            }
        }
        Err(e) => format!("<unreadable log at {}: {e}>", log_path.display()),
    }
}
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sigterm_graceful_shutdown_releases_port() {
    use std::process::Stdio;
    let db = temp_db_path("sigterm");
    // Subprocess output goes to a log file next to the db (unique via the
    // same counter) instead of Stdio::null, so a startup timeout under
    // heavy load is diagnosable: the tail shows how far startup got.
    let log_path = db.with_extension("sigterm-server.log");
    let _ = std::fs::remove_file(&log_path);
    let log_file = std::fs::File::create(&log_path).expect("create sigterm server log");
    let log_err = log_file.try_clone().expect("clone sigterm server log");
    let probe = std::net::TcpListener::bind("127.0.0.1:0").expect("probe");
    let port = probe.local_addr().expect("probe addr").port();
    drop(probe);
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_server"));
    cmd.env("DATABASE_PATH", &db)
        .env("BIND_ADDR", addr.to_string())
        .env("AUTH_ENABLED", "0")
        .env_remove("SEED_ADMIN_USERNAME")
        .env_remove("SEED_ADMIN_PASSWORD")
        .env("RUST_LOG", "info")
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(log_err));
    let mut child = cmd.spawn().expect("spawn server binary");
    let pid = child.id();
    // Cold start + db create + seed can exceed 15s under heavy machine load
    // (load 20-65 observed). Listen deadline is therefore 60s; the poll also
    // watches try_wait so a genuine early exit still fails fast. At the old
    // 15s threshold the log tail is dumped once (eprintln, no failure) so CI
    // logs show progress; the final verdict uses the 60s deadline.
    let start = tokio::time::Instant::now();
    let deadline = start + std::time::Duration::from_secs(60);
    let mut dumped_progress = false;
    loop {
        if TcpStream::connect(addr).await.is_ok() {
            break;
        }
        if let Some(status) = child.try_wait().expect("try_wait") {
            panic!(
                "server exited early {status}; {}",
                sigterm_log_tail(&log_path)
            );
        }
        let now = tokio::time::Instant::now();
        if !dumped_progress && now >= start + std::time::Duration::from_secs(15) {
            dumped_progress = true;
            eprintln!(
                "sigterm server not listening after 15s (deadline 60s); {}",
                sigterm_log_tail(&log_path)
            );
        }
        if now >= deadline {
            let tail = sigterm_log_tail(&log_path);
            let _ = child.kill();
            let _ = child.wait();
            panic!("server did not listen in 60s; {tail}");
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert_eq!(http_get_status(addr, "/health").await, 200);
    let kill = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("kill");
    assert!(kill.success());
    // Exit deadline mirrors the 60s listen deadline: under heavy load
    // (load 40-55 observed) the SIGTERM-to-exit path is scheduling-bound
    // even though the log line appears instantly (worst locally observed
    // ~12s), so the old fixed 15s window flaked. Progress is dumped once
    // at 15s so a genuine hang is still diagnosable from CI logs.
    let exit_start = tokio::time::Instant::now();
    let mut dumped_exit_progress = false;
    let waited = tokio::time::timeout(std::time::Duration::from_secs(60), async {
        loop {
            if let Some(s) = child.try_wait().expect("try_wait after SIGTERM") {
                return s;
            }
            if !dumped_exit_progress
                && tokio::time::Instant::now() >= exit_start + std::time::Duration::from_secs(15)
            {
                dumped_exit_progress = true;
                eprintln!(
                    "sigterm server not exited after 15s (deadline 60s); {}",
                    sigterm_log_tail(&log_path)
                );
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    })
    .await;
    let status = match waited {
        Ok(s) => s,
        Err(_) => {
            let tail = sigterm_log_tail(&log_path);
            let _ = child.kill();
            let _ = child.wait();
            panic!("no exit in 60s after SIGTERM; {tail}");
        }
    };
    assert!(status.success(), "graceful exit must succeed, got {status}");
    assert!(
        std::net::TcpListener::bind(addr).is_ok(),
        "port must be released"
    );
    remove_db_files(&db);
    let _ = std::fs::remove_file(&log_path);
}

// ---- r23: exact-assertion boundary additions ----
// Existing tests above assert `is_err()` / verbatim env passthrough.
// The tests below pin exact error strings / kinds and the remaining
// env variants (non-UTF8, password trim asymmetry, IPv6, user@host).

fn io_error_of<'a>(err: &'a (dyn std::error::Error + 'static)) -> Option<&'a std::io::Error> {
    err.downcast_ref::<std::io::Error>()
}

#[cfg(unix)]
#[test]
fn from_env_non_utf8_db_bind_seed_all_fall_back_exactly() {
    use std::os::unix::ffi::OsStringExt;
    let _lock = lock_env();
    let _guard = EnvGuard::new(&ALL_KEYS);
    let bad = std::ffi::OsString::from_vec(vec![0xff, 0xfe]);
    // DATABASE_PATH / BIND_ADDR non-UTF8: env_or_default treats Err(NotUnicode)
    // exactly like unset -> compiled-in defaults (not empty, not lossy).
    std::env::set_var("DATABASE_PATH", bad.clone());
    std::env::set_var("BIND_ADDR", bad.clone());
    let cfg = ServerConfig::from_env();
    assert_eq!(
        cfg.database_path, "services.db",
        "non-UTF8 DATABASE_PATH must use default"
    );
    assert_eq!(
        cfg.bind_addr, "127.0.0.1:3000",
        "non-UTF8 BIND_ADDR must use default"
    );
    // SEED non-UTF8 in either half -> None (exact), even if the other half is valid.
    std::env::set_var("SEED_ADMIN_USERNAME", bad.clone());
    std::env::set_var("SEED_ADMIN_PASSWORD", "password-ok");
    assert_eq!(
        ServerConfig::from_env().seed_admin,
        None,
        "non-UTF8 username must not seed"
    );
    std::env::set_var("SEED_ADMIN_USERNAME", "root");
    std::env::set_var("SEED_ADMIN_PASSWORD", bad);
    assert_eq!(
        ServerConfig::from_env().seed_admin,
        None,
        "non-UTF8 password must not seed"
    );
}

#[test]
fn from_env_missing_empty_and_whitespace_db_bind_exact() {
    let _lock = lock_env();
    let _guard = EnvGuard::new(&["DATABASE_PATH", "BIND_ADDR"]);
    // Missing both -> exact defaults.
    std::env::remove_var("DATABASE_PATH");
    std::env::remove_var("BIND_ADDR");
    let cfg = ServerConfig::from_env();
    assert_eq!(
        (cfg.database_path.as_str(), cfg.bind_addr.as_str()),
        ("services.db", "127.0.0.1:3000")
    );
    // Empty both -> empty verbatim (set-but-empty never falls back).
    std::env::set_var("DATABASE_PATH", "");
    std::env::set_var("BIND_ADDR", "");
    let cfg = ServerConfig::from_env();
    assert_eq!(
        (cfg.database_path.as_str(), cfg.bind_addr.as_str()),
        ("", "")
    );
    // Whitespace-only -> trimmed to empty (retained, not defaulted; prepare fails fast).
    std::env::set_var("DATABASE_PATH", " \t");
    std::env::set_var("BIND_ADDR", " 127.0.0.1:0 ");
    let cfg = ServerConfig::from_env();
    assert_eq!(
        (cfg.database_path.as_str(), cfg.bind_addr.as_str()),
        ("", "127.0.0.1:0")
    );
    // Malformed host/port text passes through verbatim; failure is prepare's job.
    std::env::set_var("BIND_ADDR", "999.999.999.999:99999");
    assert_eq!(ServerConfig::from_env().bind_addr, "999.999.999.999:99999");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_validation_exact_error_messages() {
    // Messages are EngineError::Validation rendered as `invalid service: {0}`
    // (core-engine validate_username/validate_password), surfaced via prepare '?'.
    let long_user = "a".repeat(65);
    let long_pw = "p".repeat(129);
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "ab",
            "password-ok",
            "invalid service: username must be at least 3 characters",
        ),
        (
            "  ab  ",
            "password-ok",
            "invalid service: username must be at least 3 characters",
        ),
        (
            long_user.as_str(),
            "password-ok",
            "invalid service: username must be at most 64 characters",
        ),
        (
            "bad user",
            "password-ok",
            "invalid service: username may only contain [A-Za-z0-9_.-]",
        ),
        (
            "user@host",
            "password-ok",
            "invalid service: username may only contain [A-Za-z0-9_.-]",
        ),
        (
            "ok-user",
            "short7!",
            "invalid service: password must be at least 8 characters",
        ),
        (
            "ok-user",
            long_pw.as_str(),
            "invalid service: password must be at most 128 characters",
        ),
        (
            "   ",
            "password-ok",
            "invalid service: username must be at least 3 characters",
        ),
    ];
    for (u, pw, expected) in cases {
        let db = temp_db_path("seedexact");
        let cfg = config_for(&db, Some((u, pw)));
        let err = prepare_server(&cfg)
            .await
            .expect_err("seed must fail prepare");
        assert_eq!(
            err.to_string(),
            expected,
            "seed user={u:?} pw_len={}",
            pw.chars().count()
        );
        remove_db_files(&db);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_password_not_trimmed_but_username_trimmed() {
    // Username is trimmed by validate_username; password is length-checked
    // and hashed verbatim (no trim anywhere in core-engine).
    let db = temp_db_path("pwtrim");
    let (addr, handle) =
        start_server(&config_for(&db, Some(("  pwtrim-admin  ", " pass-1234 ")))).await;
    // Stored username is the trimmed form.
    let (s1, b1) = login_status_and_body(addr, "pwtrim-admin", " pass-1234 ").await;
    assert_eq!(s1, 200, "verbatim (untrimmed) password must login: {b1}");
    assert!(
        b1.contains("\"username\":\"pwtrim-admin\""),
        "trimmed stored username: {b1}"
    );
    // The trimmed password is a DIFFERENT credential: proves no trim on password.
    let (s2, _) = login_status_and_body(addr, "pwtrim-admin", "pass-1234").await;
    assert_eq!(s2, 401, "trimmed password must not login");
    // Login-side username lookup also trims (get_user_by_username trims).
    let (s3, _) = login_status_and_body(addr, "  pwtrim-admin  ", " pass-1234 ").await;
    assert_eq!(s3, 200);
    stop_server(handle).await;
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_seed_trim_only_whitespace_variants() {
    // Leading/trailing tab/newline/NBSP around an otherwise valid username
    // trim to the stored name; interior whitespace still fails validation.
    for (seed_user, login_user, expected_status) in [
        ("\ttrim-tab\n", "trim-tab", 200u16),
        ("\u{a0}trim-nbsp\u{a0}", "trim-nbsp", 200),
        ("trim interior", "trim interior", 0), // prepare must Err; marker
    ] {
        let db = temp_db_path("trimvar");
        let cfg = config_for(&db, Some((seed_user, "trim-secret-123")));
        if expected_status == 0 {
            let err = prepare_server(&cfg)
                .await
                .expect_err("interior space must fail");
            assert_eq!(
                err.to_string(),
                "invalid service: username may only contain [A-Za-z0-9_.-]"
            );
            remove_db_files(&db);
            continue;
        }
        let (addr, handle) = start_server(&cfg).await;
        let (status, body) = login_status_and_body(addr, login_user, "trim-secret-123").await;
        assert_eq!(status, expected_status, "seed={seed_user:?}: {body}");
        assert!(
            body.contains(&format!("\"username\":\"{login_user}\"")),
            "body: {body}"
        );
        stop_server(handle).await;
        remove_db_files(&db);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_malformed_bind_exact_io_error() {
    // TcpListener::bind parse failures surface as std::io::Error InvalidInput
    // whose Display is the stdlib addr-parser message. Empty/whitespace-only
    // bind is intercepted earlier by prepare_server with an exact message
    // (see prepare_empty_db_or_bind_exact_errors).
    for (bind, needle) in [
        ("127.0.0.1:65536", "invalid port value"),
        ("127.0.0.1:abc", "invalid port value"),
        ("not-an-addr", "invalid socket address"),
    ] {
        let db = temp_db_path("bindexact");
        let mut cfg = config_for(&db, None);
        cfg.bind_addr = bind.to_string();
        let err = prepare_server(&cfg)
            .await
            .expect_err("malformed bind must fail");
        let io = io_error_of(&*err)
            .unwrap_or_else(|| panic!("bind={bind:?} err must be io::Error, got {err:?}"));
        assert_eq!(io.kind(), std::io::ErrorKind::InvalidInput, "bind={bind:?}");
        assert!(
            io.to_string().contains(needle),
            "bind={bind:?} io={io} must contain {needle:?}"
        );
        remove_db_files(&db);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_occupied_port_exact_addr_in_use() {
    let db = temp_db_path("occupied");
    let cfg = config_for(&db, None);
    let (listener, _app) = prepare_server(&cfg).await.expect("first bind");
    let addr = listener.local_addr().expect("local addr");
    let mut cfg2 = config_for(&db, None);
    cfg2.bind_addr = addr.to_string();
    let err = prepare_server(&cfg2)
        .await
        .expect_err("occupied port must fail");
    let io = io_error_of(&*err).expect("occupied err must be io::Error");
    assert_eq!(
        io.kind(),
        std::io::ErrorKind::AddrInUse,
        "occupied port kind"
    );
    #[cfg(unix)]
    assert_eq!(
        io.raw_os_error(),
        Some(98),
        "linux EADDRINUSE=98, got {io:?}"
    );
    drop(listener);
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_ipv6_loopback_bind_succeeds() {
    // Host variant not covered before: bracketed IPv6 loopback with :0.
    let db = temp_db_path("ipv6");
    let mut cfg = config_for(&db, None);
    cfg.bind_addr = "[::1]:0".to_string();
    match prepare_server(&cfg).await {
        Ok((listener, _)) => {
            let addr = listener.local_addr().expect("v6 addr");
            assert!(addr.ip().is_ipv6(), "expected IPv6, got {addr}");
            assert_eq!(addr.ip(), std::net::IpAddr::from([0,0,0,0,0,0,0,1]));
            assert_ne!(addr.port(), 0);
        }
        Err(e) => panic!("IPv6 loopback bind must succeed on this host, got {e} (environmental IPv6 absence would be a defect of the host, not the code)"),
    }
    remove_db_files(&db);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_db_path_parent_is_file_exact() {
    // Parent component is a regular file -> storage error naming the path.
    let parent = temp_db_path("parentfile");
    std::fs::write(&parent, b"not a dir").expect("write parent file");
    let bad = parent.join("child.db");
    let cfg = config_for(&bad, None);
    let err = prepare_server(&cfg)
        .await
        .expect_err("db under a file must fail");
    let msg = err.to_string();
    assert!(
        msg.starts_with("database error:"),
        "parent-is-file msg must be storage Database variant: {msg}"
    );
    // Exact rusqlite extended message (observed): path-qualified SQLITE_CANTOPEN.
    assert_eq!(
        msg,
        format!(
            "database error: unable to open database file: {}",
            bad.display()
        )
    );
    let _ = std::fs::remove_file(&parent);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_db_in_missing_dir_exact_storage_error() {
    let missing = std::env::temp_dir().join(format!(
        "one-server-missingdir-{}/no.db",
        std::process::id()
    ));
    let cfg = config_for(&missing, None);
    let err = prepare_server(&cfg)
        .await
        .expect_err("missing dir must fail");
    let msg = err.to_string();
    // rusqlite/SQLite: unable to open database file (SQLITE_CANTOPEN)
    assert!(
        msg.starts_with("database error:"),
        "missing-dir msg prefix: {msg}"
    );
    assert!(
        msg.contains("unable to open database file"),
        "missing-dir msg cause: {msg}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn prepare_empty_db_or_bind_exact_errors() {
    // Empty/whitespace-only DATABASE_PATH must fail fast before any engine
    // opens the real (temp) file; empty BIND_ADDR likewise before bind.
    // Order: database is validated before bind.
    let cases: Vec<(&str, &str, &str)> = vec![
        ("", "127.0.0.1:0", "DATABASE_PATH must not be empty"),
        ("   ", "127.0.0.1:0", "DATABASE_PATH must not be empty"),
        (" \t\n", "127.0.0.1:0", "DATABASE_PATH must not be empty"),
        ("ignored.db", "", "BIND_ADDR must not be empty"),
        ("ignored.db", "   ", "BIND_ADDR must not be empty"),
        ("", "", "DATABASE_PATH must not be empty"),
    ];
    for (db, bind, expected) in cases {
        let temp_db = temp_db_path("emptycfg");
        // For bind-only cases the db field is replaced with empty-check
        // bypass: use a real temp path so bind validation is reached.
        let mut cfg = config_for(&temp_db, None);
        cfg.database_path = if db == "ignored.db" {
            temp_db.to_string_lossy().into_owned()
        } else {
            db.to_string()
        };
        cfg.bind_addr = bind.to_string();
        let result = prepare_server(&cfg).await;
        match result {
            Ok((_listener, _app)) => {
                panic!("db={db:?} bind={bind:?} must Err with {expected:?}")
            }
            Err(err) => {
                assert_eq!(err.to_string(), expected, "db={db:?} bind={bind:?}");
                let io = io_error_of(&*err);
                assert!(io.is_some(), "err must be io::Error, got {err:?}");
                if let Some(io_err) = io {
                    assert_eq!(
                        io_err.kind(),
                        std::io::ErrorKind::InvalidInput,
                        "db={db:?} bind={bind:?} kind"
                    );
                }
            }
        }
        if db != "ignored.db" {
            assert!(
                !temp_db.exists(),
                "fail-fast must not create temp db for db={db:?}"
            );
        }
        remove_db_files(&temp_db);
    }
}
