use super::*;

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

#[test]
fn route_backend_groups() {
    match parse_route(args(&["login", "alice"])).unwrap() {
        Route::Backend(back) => {
            assert_eq!(back.args, args(&["login", "alice"]));
            assert!(!back.json);
            assert_eq!(back.api_base, None);
        }
        Route::Local(_) => panic!("expected backend route"),
    }
}

#[test]
fn route_local_commands_stay_local() {
    for cmd in ["new", "add", "dev", "build", "help"] {
        match parse_route(args(&[cmd])).unwrap() {
            Route::Local(argv) => assert_eq!(argv, args(&[cmd])),
            Route::Backend(_) => panic!("{cmd} must stay local"),
        }
    }
}

#[test]
fn route_strips_global_flags() {
    match parse_route(args(&["--json", "--api-base", "http://x:9", "me"])).unwrap() {
        Route::Backend(back) => {
            assert!(back.json);
            assert_eq!(back.api_base.as_deref(), Some("http://x:9"));
            assert_eq!(back.args, args(&["me"]));
        }
        Route::Local(_) => panic!("expected backend route"),
    }
    match parse_route(args(&["--api-base=http://y:9", "sync", "3"])).unwrap() {
        Route::Backend(back) => {
            assert_eq!(back.api_base.as_deref(), Some("http://y:9"));
            assert_eq!(back.args, args(&["sync", "3"]));
        }
        Route::Local(_) => panic!("expected backend route"),
    }
}

#[test]
fn route_local_reinjects_global_flags() {
    // 本地命令带全局旗标时原样交回，本地解析会报 unknown option。
    match parse_route(args(&["--json", "new", "app"])).unwrap() {
        Route::Local(argv) => assert_eq!(argv, args(&["--json", "new", "app"])),
        Route::Backend(_) => panic!("expected local route"),
    }
}

#[test]
fn flag_value_reads_both_forms() {
    let argv = args(&["--role", "admin", "--limit=10"]);
    assert_eq!(
        flag_value(&argv, "--role").unwrap().as_deref(),
        Some("admin")
    );
    assert_eq!(flag_value(&argv, "--limit").unwrap().as_deref(), Some("10"));
    assert_eq!(flag_value(&argv, "--missing").unwrap(), None);
    assert!(flag_value(&args(&["--role"]), "--role").is_err());
}

#[test]
fn paging_defaults_and_parses() {
    assert_eq!(paging(&args(&[])).unwrap(), (50, 0));
    assert_eq!(
        paging(&args(&["--limit", "5", "--offset=2"])).unwrap(),
        (5, 2)
    );
    assert!(paging(&args(&["--limit", "abc"])).is_err());
}

#[test]
fn positional_skips_flag_values() {
    let argv = args(&["create", "bob", "--password", "pw", "--role", "admin"]);
    assert_eq!(
        positional(&argv, &["--password", "--role"]).as_deref(),
        Some("create")
    );
    let argv = args(&["bob", "--password=pw"]);
    assert_eq!(positional(&argv, &["--password"]).as_deref(), Some("bob"));
}

#[test]
fn timeout_maps_to_backend_busy() {
    let timeout = ApiError::Timeout("operation timed out".into());
    assert!(map_err(timeout.clone()).starts_with("backend busy"));
    assert!(map_login_err(timeout).starts_with("backend busy"));
    let transport = ApiError::Transport("offline".into());
    assert!(map_err(transport.clone()).starts_with("cannot reach backend"));
    assert!(map_login_err(transport).starts_with("cannot reach backend"));
}

#[test]
fn token_path_prefers_xdg() {
    let _lock = lock_env();
    // 仅在 XDG_CONFIG_HOME 显式设置时断言其优先级；HOME 缺失时跳过。
    let previous = env::var("XDG_CONFIG_HOME").ok();
    let previous_home = env::var("HOME").ok();
    env::set_var("XDG_CONFIG_HOME", "/tmp/xdg-test");
    let path = token_path().expect("path with XDG set");
    assert_eq!(path, PathBuf::from("/tmp/xdg-test/one/token"));
    match previous {
        Some(value) => env::set_var("XDG_CONFIG_HOME", value),
        None => env::remove_var("XDG_CONFIG_HOME"),
    }
    let _ = previous_home;
}

// ONE_PASSWORD 串行锁：同二进制测试多线程并行运行，env 用例须互斥，
// 且每条用例保存并恢复调用前的 ONE_PASSWORD，避免污染其他用例。
static ONE_PASSWORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_one_password() -> std::sync::MutexGuard<'static, ()> {
    ONE_PASSWORD_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn password_from_flag_beats_env_both_forms() {
    let _guard = lock_one_password();
    let previous = env::var("ONE_PASSWORD").ok();
    env::set_var("ONE_PASSWORD", "env-secret");
    let spaced = password_from(&args(&["--password", "flag-secret"]));
    let equals = password_from(&args(&["--password=flag-secret"]));
    match previous {
        Some(value) => env::set_var("ONE_PASSWORD", value),
        None => env::remove_var("ONE_PASSWORD"),
    }
    assert_eq!(spaced, Ok("flag-secret".to_string()));
    assert_eq!(equals, Ok("flag-secret".to_string()));
}

#[test]
fn password_from_env_when_no_flag() {
    let _guard = lock_one_password();
    let previous = env::var("ONE_PASSWORD").ok();
    env::set_var("ONE_PASSWORD", "env-secret");
    let result = password_from(&args(&[]));
    match previous {
        Some(value) => env::set_var("ONE_PASSWORD", value),
        None => env::remove_var("ONE_PASSWORD"),
    }
    assert_eq!(result, Ok("env-secret".to_string()));
}

#[test]
fn password_from_empty_env_is_missing() {
    let _guard = lock_one_password();
    let previous = env::var("ONE_PASSWORD").ok();
    env::set_var("ONE_PASSWORD", "");
    let result = password_from(&args(&[]));
    match previous {
        Some(value) => env::set_var("ONE_PASSWORD", value),
        None => env::remove_var("ONE_PASSWORD"),
    }
    assert_eq!(
        result,
        Err("missing --password (or set ONE_PASSWORD)".to_string())
    );
}

#[test]
fn password_from_no_flag_no_env_is_missing() {
    let _guard = lock_one_password();
    let previous = env::var("ONE_PASSWORD").ok();
    env::remove_var("ONE_PASSWORD");
    let result = password_from(&args(&[]));
    match previous {
        Some(value) => env::set_var("ONE_PASSWORD", value),
        None => env::remove_var("ONE_PASSWORD"),
    }
    assert_eq!(
        result,
        Err("missing --password (or set ONE_PASSWORD)".to_string())
    );
}

fn status_err(status: u16, code: &str, message: &str) -> ApiError {
    ApiError::Status {
        status,
        code: Some(code.to_string()),
        message: message.to_string(),
    }
}

#[test]
fn map_err_status_branches_exact_hints() {
    // Display: `server returned HTTP {status} ({code:?}): {message}`，
    // code 为 Some(...) 时 Debug 带引号，故全串可精确断言。
    assert_eq!(
        map_err(status_err(401, "unauthorized", "bad token")),
        "unauthorized (server returned HTTP 401 (Some(\"unauthorized\")): bad token); \
             run `one login <username>` first"
    );
    assert_eq!(
        map_err(status_err(403, "forbidden", "not admin")),
        "forbidden (server returned HTTP 403 (Some(\"forbidden\")): not admin); \
             this command needs an administrator account"
    );
    assert_eq!(
        map_err(status_err(404, "not_found", "missing")),
        "not found (server returned HTTP 404 (Some(\"not_found\")): missing); \
             check the id or run the list command first"
    );
    assert_eq!(
        map_err(status_err(409, "conflict", "dup")),
        "conflict (server returned HTTP 409 (Some(\"conflict\")): dup); \
             the resource already exists or changed concurrently"
    );
    assert_eq!(
        map_err(status_err(503, "http_error", "down")),
        "transient backend error (server returned HTTP 503 (Some(\"http_error\")): down); \
             retry shortly"
    );
    // 非重试型状态与 Decode 原样透传，不加任何提示后缀。
    assert_eq!(
        map_err(status_err(500, "internal_error", "boom")),
        "server returned HTTP 500 (Some(\"internal_error\")): boom"
    );
    assert_eq!(
        map_err(ApiError::Decode("bad json".into())),
        "invalid response: bad json"
    );
    // login 的 401 不走 map_err：不应提示“先登录”，原样透传。
    let login_err = map_login_err(status_err(401, "unauthorized", "bad creds"));
    assert_eq!(
        login_err,
        "server returned HTTP 401 (Some(\"unauthorized\")): bad creds"
    );
    assert!(!login_err.contains("run `one login"));
}

#[test]
fn parse_route_boundary_cases() {
    // `--api-base` 无值：精确错误文案。
    assert_eq!(
        parse_route(args(&["--api-base"])).err(),
        Some("--api-base requires a value".to_string())
    );
    // `--api-base=` 空值：后端路由保留空串（由 ApiConfig::new 回退默认）。
    match parse_route(args(&["--api-base=", "me"])).unwrap() {
        Route::Backend(back) => assert_eq!(back.api_base.as_deref(), Some("")),
        Route::Local(_) => panic!("expected backend route"),
    }
    // 重复 `--api-base`：后者覆盖前者；`--json` 位置不限，子命令后亦剥离。
    match parse_route(args(&[
        "--api-base",
        "http://a:1",
        "--api-base=http://b:2",
        "me",
        "--json",
    ]))
    .unwrap()
    {
        Route::Backend(back) => {
            assert_eq!(back.api_base.as_deref(), Some("http://b:2"));
            assert!(back.json);
            assert_eq!(back.args, args(&["me"]));
        }
        Route::Local(_) => panic!("expected backend route"),
    }
    // 本地命令带 `--api-base=<v>`：重注入为等号形式（非空格形式）。
    match parse_route(args(&["--api-base", "http://a:1", "new", "app"])).unwrap() {
        Route::Local(argv) => {
            assert_eq!(argv, args(&["--api-base=http://a:1", "new", "app"]))
        }
        Route::Backend(_) => panic!("expected local route"),
    }
    // 空 argv：本地路由原样返回空。
    match parse_route(vec![]).unwrap() {
        Route::Local(argv) => assert!(argv.is_empty()),
        Route::Backend(_) => panic!("expected local route"),
    }
}

#[test]
fn paging_rejects_invalid_offset_negative_and_missing() {
    assert_eq!(
        paging(&args(&["--offset=xyz"])).unwrap_err(),
        "invalid --offset 'xyz'; expected a non-negative integer"
    );
    assert_eq!(
        paging(&args(&["--limit", "-1"])).unwrap_err(),
        "invalid --limit '-1'; expected a non-negative integer"
    );
    assert_eq!(
        paging(&args(&["--limit"])).unwrap_err(),
        "--limit requires a value"
    );
    // flag_value 等号形式空值同样走解析失败分支（精确文案含空串）。
    assert_eq!(
        paging(&args(&["--offset="])).unwrap_err(),
        "invalid --offset ''; expected a non-negative integer"
    );
    // 边界合法值：0 与带空白的数值（trim 后解析）。
    assert_eq!(
        paging(&args(&["--limit", " 0 ", "--offset", "0"])).unwrap(),
        (0, 0)
    );
}

// token 相关 env（XDG_CONFIG_HOME/HOME/ONE_TOKEN）串行锁 + 守卫恢复：
// 与 token_path_prefers_xdg 共用同一把锁，避免并行用例互扰 env。
static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct EnvGuard {
    xdg: Option<String>,
    home: Option<String>,
    appdata: Option<String>,
    one_token: Option<String>,
}

impl EnvGuard {
    fn install() -> Self {
        let guard = Self {
            xdg: env::var("XDG_CONFIG_HOME").ok(),
            home: env::var("HOME")
                .ok()
                .or_else(|| env::var_os("HOME").map(|v| v.to_string_lossy().into_owned())),
            appdata: env::var("APPDATA").ok(),
            one_token: env::var("ONE_TOKEN").ok(),
        };
        guard
    }
    fn set(&self, key: &str, value: Option<&str>) {
        match value {
            Some(v) => env::set_var(key, v),
            None => env::remove_var(key),
        }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        self.set("XDG_CONFIG_HOME", self.xdg.as_deref());
        self.set("HOME", self.home.as_deref());
        self.set("APPDATA", self.appdata.as_deref());
        self.set("ONE_TOKEN", self.one_token.as_deref());
    }
}

#[test]
fn token_env_priority_file_roundtrip_and_fallback_paths() {
    let _lock = lock_env();
    let _guard = EnvGuard::install();

    let root = env::temp_dir().join(format!(
        "one-cli-token-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = fs::remove_dir_all(&root);
    #[cfg(target_os = "windows")]
    let config_base = {
        let appdata = root.join("appdata");
        env::set_var("APPDATA", &appdata);
        appdata
    };
    #[cfg(not(target_os = "windows"))]
    let config_base = {
        let xdg = root.join("xdg");
        env::set_var("XDG_CONFIG_HOME", &xdg);
        xdg
    };
    env::remove_var("ONE_TOKEN");

    // 无文件无 env：need_token 精确错误文案。
    assert_eq!(
        need_token().unwrap_err(),
        "not logged in; run `one login <username> --password <pw>` (or set ONE_TOKEN)"
    );

    // save -> load 往返：文件内容为原 token，load_token trim 后返回；0600。
    save_token("file-token-123").expect("save_token");
    let path = token_path().expect("token path");
    assert_eq!(path, config_base.join("one").join("token"));
    assert_eq!(
        fs::read_to_string(&path).expect("read token file"),
        "file-token-123"
    );
    assert_eq!(load_token().as_deref(), Some("file-token-123"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "token file mode must be 0600");
        let dir_mode = fs::metadata(path.parent().unwrap())
            .expect("dir metadata")
            .permissions()
            .mode();
        assert_eq!(dir_mode & 0o777, 0o700, "config dir mode must be 0700");
    }
    // 原子覆盖：再次保存替换内容，目录内不遗留临时文件。
    save_token("file-token-456").expect("overwrite save_token");
    assert_eq!(
        fs::read_to_string(&path).expect("read overwritten token file"),
        "file-token-456"
    );
    let entries: Vec<String> = fs::read_dir(path.parent().unwrap())
        .expect("read config dir")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec!["token".to_string()]);
    save_token("file-token-123").expect("restore token");

    // ONE_TOKEN（含空白）优先于文件且被 trim。
    env::set_var("ONE_TOKEN", "  env-token\t");
    assert_eq!(need_token().as_deref(), Ok("env-token"));
    // ONE_TOKEN 仅空白：回退到文件 token。
    env::set_var("ONE_TOKEN", "   ");
    assert_eq!(load_token().as_deref(), Some("file-token-123"));

    // clear_token 删除文件；无 env 时 need_token 回到精确错误。
    env::remove_var("ONE_TOKEN");
    clear_token();
    assert!(!path.exists());
    assert_eq!(load_token(), None);
    assert!(need_token().is_err());

    #[cfg(not(target_os = "windows"))]
    {
        // XDG 为纯空白：回退 HOME/.config/one/token。
        env::set_var("XDG_CONFIG_HOME", "   ");
        env::set_var("HOME", root.join("home"));
        assert_eq!(
            token_path(),
            Some(root.join("home").join(".config/one/token"))
        );
        // XDG 未设置且 HOME 未设置：None（无从落盘）。
        env::remove_var("XDG_CONFIG_HOME");
        env::remove_var("HOME");
        assert_eq!(token_path(), None);
    }
    #[cfg(target_os = "windows")]
    {
        // Windows：APPDATA 缺失或为空时无从落盘。
        env::remove_var("APPDATA");
        assert_eq!(token_path(), None);
        env::set_var("APPDATA", "");
        assert_eq!(token_path(), None);
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn save_token_propagates_directory_failure_without_writing() {
    let _lock = lock_env();
    let _guard = EnvGuard::install();
    let root = env::temp_dir().join(format!(
        "one-cli-token-failure-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let blocker = root.join("blocker");
    fs::write(&blocker, "not a directory").unwrap();
    #[cfg(target_os = "windows")]
    env::set_var("APPDATA", &blocker);
    #[cfg(not(target_os = "windows"))]
    env::set_var("XDG_CONFIG_HOME", &blocker);
    env::remove_var("ONE_TOKEN");
    let err = save_token("must-not-be-written").expect_err("save_token must fail");
    assert!(err.starts_with("create config dir:"), "err={err}");
    assert!(!blocker.join("one").exists());
    assert_eq!(load_token(), None);
    let _ = fs::remove_dir_all(&root);
}
