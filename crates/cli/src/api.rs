//! `one` CLI 与真实后端的接线：经 `api-client` 调用服务网格 API。
//!
//! 命令面：
//! - `one login <username> [--password <pw>]` 登录并把 token 写入
//!   `~/.config/one/token`（XDG_CONFIG_HOME 优先）；
//! - `one logout` 登出并删除本地 token 文件；
//! - `one me` 查看当前登录用户；
//! - `one users list|create|delete` 用户管理（需 admin）；
//! - `one services list|get|register` 服务目录；
//! - `one tickets list|create|set-status` 工单；
//! - `one resources list|get|upsert|delete` 通用资源；
//! - `one sync <instances>` 工作区同步计数。
//!
//! 全局旗标（放在子命令之前）：`--api-base <url>` 覆盖后端地址，
//! `--json` 输出原始 JSON。密码仅经命令行参数或 `ONE_PASSWORD` 环境变量
//! 传入，明文永不写盘；token 是唯一落盘的凭据（权限 0600）。

use api_client::{ApiConfig, ApiError, HttpApiClient};
use shared_types::{
    CreateTicketRequest, CreateUserRequest, LoginRequest, Role, ServiceItem, ServiceStatus,
    TicketStatus, UpsertResourceRequest,
};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

/// 子命令组路由结果：本地直接执行，或者把剩余参数交给后端模块。
pub enum Route {
    /// 后端命令，参数已经剥离全局旗标。
    Backend(BackendArgs),
    /// 本地命令（脚手架 / cargo 透传）。
    Local(Vec<String>),
}

/// 剥离全局旗标后的后端参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendArgs {
    /// 后端地址覆盖（`--api-base`）。
    pub api_base: Option<String>,
    /// 是否以 JSON 输出（`--json`）。
    pub json: bool,
    /// 剩余子命令参数，第一个元素为子命令组名。
    pub args: Vec<String>,
}

/// 解析命令行：剥离 `--api-base` / `--json` 全局旗标后分流到后端命令组，
/// 其余原样交回本地脚手架命令（`new` / `add` / `dev` / `build` / `help`）。
pub fn parse_route(argv: Vec<String>) -> Result<Route, String> {
    let mut api_base = None;
    let mut json = false;
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].clone();
        if let Some(value) = arg.strip_prefix("--api-base=") {
            api_base = Some(value.to_string());
            i += 1;
            continue;
        }
        match arg.as_str() {
            "--api-base" => {
                i += 1;
                let value = argv.get(i).ok_or("--api-base requires a value")?.clone();
                api_base = Some(value);
            }
            "--json" => json = true,
            _ => rest.push(arg),
        }
        i += 1;
    }
    match rest.first().map(String::as_str) {
        Some(
            "login" | "logout" | "me" | "users" | "services" | "tickets" | "resources" | "sync",
        ) => Ok(Route::Backend(BackendArgs {
            api_base,
            json,
            args: rest,
        })),
        _ => {
            // 本地命令保持原 argv（含全局旗标会报 unknown option，符合预期）。
            if api_base.is_some() || json {
                let mut local = Vec::with_capacity(argv.len());
                if let Some(value) = &api_base {
                    local.push(format!("--api-base={value}"));
                }
                if json {
                    local.push("--json".to_string());
                }
                local.extend(rest);
                Ok(Route::Local(local))
            } else {
                Ok(Route::Local(argv))
            }
        }
    }
}

/// 执行一条后端命令。`argv` 第一个元素是子命令组名。
pub fn run_backend(args: BackendArgs) -> Result<(), String> {
    let BackendArgs {
        api_base,
        json,
        args,
    } = args;
    let Some(group) = args.first().cloned() else {
        print_backend_help();
        return Ok(());
    };
    let rest: Vec<String> = args.into_iter().skip(1).collect();
    match group.as_str() {
        "login" => cmd_login(&api_base, json, &rest),
        "logout" => cmd_logout(&api_base, json, &rest),
        "me" => cmd_me(&api_base, json, &rest),
        "users" => cmd_users(&api_base, json, &rest),
        "services" => cmd_services(&api_base, json, &rest),
        "tickets" => cmd_tickets(&api_base, json, &rest),
        "resources" => cmd_resources(&api_base, json, &rest),
        "sync" => cmd_sync(&api_base, json, &rest),
        other => Err(format!("unknown backend command '{other}'; run `one help`")),
    }
}

fn print_backend_help() {
    println!("one — 后端命令（经 api-client 调用服务网格 API）");
    println!();
    println!("全局旗标（放在子命令之前）：--api-base <url>  --json");
    println!("Commands:");
    println!("  one login <username> [--password <pw>]");
    println!("  one logout");
    println!("  one me");
    println!("  one users list [--limit N] [--offset N]");
    println!("  one users create <username> --password <pw> --role admin|operator|viewer");
    println!("  one users delete <user-id>");
    println!("  one services list [--category C] [--limit N] [--offset N]");
    println!("  one services get <service-id>");
    println!("  one services register <id> --name N [--category C] [--platforms a,b]");
    println!(
        "       [--status healthy|degraded|down|unknown] [--latency-ms N] [--description TEXT]"
    );
    println!("  one tickets list [--service-id ID] [--status open|in_progress|resolved|closed]");
    println!("       [--limit N] [--offset N]");
    println!("  one tickets create <service-id> --payload TEXT");
    println!("  one tickets set-status <ticket-id> <open|in_progress|resolved|closed>");
    println!("  one resources list [--kind K] [--limit N] [--offset N]");
    println!("  one resources get <resource-id>");
    println!("  one resources upsert <id> --kind K --data '<json>'");
    println!("  one resources delete <resource-id>");
    println!("  one sync <instances>");
    println!();
    println!("凭据：login 成功后 token 写入 ~/.config/one/token（0600）；");
    println!("密码仅经 --password 或环境变量 ONE_PASSWORD 传入，永不写盘。");
}

fn block_on<F: std::future::Future>(future: F) -> Result<F::Output, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("failed to start async runtime: {e}"))?;
    Ok(runtime.block_on(future))
}

/// 在当前线程 runtime 上执行一次 API 调用，错误统一映射为用户文案。
fn call<T, F>(future: F) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, ApiError>>,
{
    call_with(future, map_err)
}

/// 同 `call`，但用调用方给定的错误映射（login 的 401 不应提示先登录）。
fn call_with<T, F>(future: F, map: impl Fn(ApiError) -> String) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, ApiError>>,
{
    block_on(future).and_then(|result| result.map_err(map))
}

fn map_err(error: ApiError) -> String {
    match &error {
        ApiError::Timeout(_) => {
            format!("backend busy ({error}); retry shortly")
        }
        ApiError::Transport(_) => {
            format!("cannot reach backend ({error}); is `one server` running?")
        }
        ApiError::Status { .. } if error.is_unauthorized() => {
            format!("unauthorized ({error}); run `one login <username>` first")
        }
        ApiError::Status { .. } if error.is_forbidden() => {
            format!("forbidden ({error}); this command needs an administrator account")
        }
        ApiError::Status { .. } if error.is_not_found() => {
            format!("not found ({error}); check the id or run the list command first")
        }
        ApiError::Status { .. } if error.is_conflict() => {
            format!("conflict ({error}); the resource already exists or changed concurrently")
        }
        ApiError::Status { .. } if error.is_retryable() => {
            format!("transient backend error ({error}); retry shortly")
        }
        _ => error.to_string(),
    }
}

fn map_login_err(error: ApiError) -> String {
    match &error {
        ApiError::Timeout(_) => {
            format!("backend busy ({error}); retry shortly")
        }
        ApiError::Transport(_) => {
            format!("cannot reach backend ({error}); is `one server` running?")
        }
        _ => error.to_string(),
    }
}

fn print_value<T: serde::Serialize>(value: &T, json: bool, render: impl Fn(&T) -> String) {
    if json {
        match serde_json::to_string_pretty(value) {
            Ok(text) => println!("{text}"),
            Err(error) => println!("{error}"),
        }
    } else {
        println!("{}", render(value));
    }
}

fn config(api_base: &Option<String>) -> ApiConfig {
    match api_base {
        Some(base) => ApiConfig::new(base.clone()),
        None => ApiConfig::load(),
    }
}

fn client(api_base: &Option<String>) -> HttpApiClient {
    let mut client = HttpApiClient::new(config(api_base));
    if let Some(token) = load_token() {
        client = client.with_token(token);
    }
    client
}

/// token 文件路径：`$XDG_CONFIG_HOME/one/token` 或 `~/.config/one/token`。
pub fn token_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return Some(PathBuf::from(xdg).join("one").join("token"));
        }
    }
    let home = env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("one")
            .join("token"),
    )
}

fn load_token() -> Option<String> {
    // 显式环境变量优先于文件，方便脚本与 CI 注入。
    if let Ok(token) = env::var("ONE_TOKEN") {
        let token = token.trim();
        if !token.is_empty() {
            return Some(token.to_string());
        }
    }
    let path = token_path()?;
    let text = fs::read_to_string(path).ok()?;
    let token = text.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn save_token(token: &str) -> Result<(), String> {
    let path = token_path().ok_or("no home directory to store the token")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
    }
    fs::write(&path, token).map_err(|e| format!("write token file: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn clear_token() {
    if let Some(path) = token_path() {
        let _ = fs::remove_file(path);
    }
}

fn need_token() -> Result<String, String> {
    load_token().ok_or_else(|| {
        "not logged in; run `one login <username> --password <pw>` (or set ONE_TOKEN)".to_string()
    })
}

fn password_from(args: &[String]) -> Result<String, String> {
    if let Some(value) = flag_value(args, "--password")? {
        return Ok(value);
    }
    if let Ok(value) = env::var("ONE_PASSWORD") {
        if !value.is_empty() {
            return Ok(value);
        }
    }
    Err("missing --password (or set ONE_PASSWORD)".to_string())
}

/// 读取 `--flag value` 或 `--flag=value`。
fn flag_value(args: &[String], flag: &str) -> Result<Option<String>, String> {
    let prefix = format!("{flag}=");
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(value) = arg.strip_prefix(&prefix) {
            return Ok(Some(value.to_string()));
        }
        if arg == flag {
            let value = args
                .get(i + 1)
                .ok_or_else(|| format!("{flag} requires a value"))?;
            return Ok(Some(value.clone()));
        }
        i += 1;
    }
    Ok(None)
}

/// 取第一个非旗标位置参数（子命令名之后的实参）。
fn positional(args: &[String], skip_flags: &[&str]) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if skip_flags.contains(&arg.as_str()) {
            i += 2;
            continue;
        }
        if arg.starts_with("--") {
            i += 1;
            continue;
        }
        return Some(arg.clone());
    }
    None
}

fn paging(args: &[String]) -> Result<(u32, u32), String> {
    let limit = match flag_value(args, "--limit")? {
        Some(value) => value
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("invalid --limit '{value}'; expected a non-negative integer"))?,
        None => 50,
    };
    let offset = match flag_value(args, "--offset")? {
        Some(value) => value
            .trim()
            .parse::<u32>()
            .map_err(|_| format!("invalid --offset '{value}'; expected a non-negative integer"))?,
        None => 0,
    };
    Ok((limit, offset))
}

fn cmd_login(api_base: &Option<String>, json: bool, args: &[String]) -> Result<(), String> {
    let username =
        positional(args, &["--password"]).ok_or("usage: one login <username> [--password <pw>]")?;
    let password = password_from(args)?;
    let client = HttpApiClient::new(config(api_base));
    let request = LoginRequest { username, password };
    let response = call_with(client.login(&request), map_login_err)?;
    save_token(&response.token)?;
    if json {
        print_value(&response, true, |_| unreachable!());
    } else {
        println!(
            "logged in as {} ({})",
            response.user.username, response.user.role
        );
        println!(
            "token saved to {}",
            token_path().map_or_else(|| "?".to_string(), |p| p.display().to_string())
        );
        println!("expires at {}", response.expires_at);
    }
    Ok(())
}

fn cmd_logout(api_base: &Option<String>, _json: bool, _args: &[String]) -> Result<(), String> {
    let token = need_token()?;
    let client = HttpApiClient::new(config(api_base)).with_token(token);
    let result = call(client.logout());
    // 即使服务端会话已过期，本地 token 也必须清掉。
    clear_token();
    result?;
    println!("logged out");
    Ok(())
}

fn cmd_me(api_base: &Option<String>, json: bool, _args: &[String]) -> Result<(), String> {
    need_token()?;
    let client = client(api_base);
    let user = call(client.me())?;
    print_value(&user, json, |u| {
        format!(
            "{} ({}, id={}, created {})",
            u.username, u.role, u.id, u.created_at
        )
    });
    Ok(())
}

fn cmd_users(api_base: &Option<String>, json: bool, args: &[String]) -> Result<(), String> {
    let sub = args
        .first()
        .map(String::as_str)
        .ok_or("usage: one users <list|create|delete> ...")?;
    let rest = &args[1..];
    match sub {
        "list" => {
            let (limit, offset) = paging(rest)?;
            let client = client(api_base);
            let page = call(client.list_users(limit, offset))?;
            print_value(&page, json, |p| {
                let mut out = format!(
                    "{} user(s), showing {} (limit={}, offset={})\n",
                    p.total,
                    p.items.len(),
                    p.limit,
                    p.offset
                );
                for user in &p.items {
                    out.push_str(&format!(
                        "  {}  {}  {}\n",
                        user.id, user.username, user.role
                    ));
                }
                out
            });
            Ok(())
        }
        "create" => {
            let username = positional(rest, &["--password", "--role"])
                .ok_or("usage: one users create <username> --password <pw> --role ...")?;
            let password = password_from(rest)?;
            let role = match flag_value(rest, "--role")? {
                Some(value) => Role::from_str(&value).map_err(|_| {
                    format!("unsupported role '{value}'; expected admin|operator|viewer")
                })?,
                None => Role::Viewer,
            };
            let request = CreateUserRequest {
                username,
                password,
                role,
            };
            let client = client(api_base);
            let user = call(client.create_user(&request))?;
            print_value(&user, json, |u| {
                format!("created {} ({}, id={})", u.username, u.role, u.id)
            });
            Ok(())
        }
        "delete" => {
            let user_id = positional(rest, &[]).ok_or("usage: one users delete <user-id>")?;
            let client = client(api_base);
            call(client.delete_user(&user_id))?;
            println!("deleted user {user_id}");
            Ok(())
        }
        other => Err(format!(
            "unknown users subcommand '{other}'; expected list|create|delete"
        )),
    }
}

fn cmd_services(api_base: &Option<String>, json: bool, args: &[String]) -> Result<(), String> {
    let sub = args
        .first()
        .map(String::as_str)
        .ok_or("usage: one services <list|get|register> ...")?;
    let rest = &args[1..];
    match sub {
        "list" => {
            let (limit, offset) = paging(rest)?;
            let category = flag_value(rest, "--category")?;
            let client = client(api_base);
            let page = call(client.list_services(category.as_deref(), limit, offset))?;
            print_value(&page, json, |p| {
                let mut out = format!(
                    "{} service(s), showing {} (limit={}, offset={})\n",
                    p.total,
                    p.items.len(),
                    p.limit,
                    p.offset
                );
                for item in &p.items {
                    out.push_str(&format!(
                        "  {}  {}  [{}]  {}  {}ms\n",
                        item.id, item.name, item.category, item.status, item.latency_ms
                    ));
                }
                out
            });
            Ok(())
        }
        "get" => {
            let service_id = positional(rest, &[]).ok_or("usage: one services get <service-id>")?;
            let client = client(api_base);
            let item = call(client.get_service(&service_id))?;
            print_value(&item, json, |s| {
                format!(
                    "{} ({}) [{}] status={} latency={}ms platforms=[{}]\n{}",
                    s.name,
                    s.id,
                    s.category,
                    s.status,
                    s.latency_ms,
                    s.platforms.join(","),
                    s.description
                )
            });
            Ok(())
        }
        "register" => {
            let id = positional(
                rest,
                &[
                    "--name",
                    "--category",
                    "--platforms",
                    "--status",
                    "--latency-ms",
                    "--description",
                ],
            )
            .ok_or("usage: one services register <id> --name <name> ...")?;
            let name = flag_value(rest, "--name")?
                .ok_or("usage: one services register <id> --name <name> ...")?;
            let category = flag_value(rest, "--category")?.unwrap_or_default();
            let platforms = match flag_value(rest, "--platforms")? {
                Some(value) => value
                    .split(',')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect(),
                None => Vec::new(),
            };
            let status = match flag_value(rest, "--status")? {
                Some(value) => ServiceStatus::from_str(&value).map_err(|_| {
                    format!("unsupported status '{value}'; expected healthy|degraded|down|unknown")
                })?,
                None => ServiceStatus::Unknown,
            };
            let latency_ms = match flag_value(rest, "--latency-ms")? {
                Some(value) => value.trim().parse::<u32>().map_err(|_| {
                    format!("invalid --latency-ms '{value}'; expected a non-negative integer")
                })?,
                None => 0,
            };
            let description = flag_value(rest, "--description")?.unwrap_or_default();
            let item = ServiceItem {
                id,
                name,
                category,
                platforms,
                status,
                latency_ms,
                description,
            };
            let client = client(api_base);
            let outcome = call(client.register_service(&item))?;
            print_value(&outcome.value, json, |s| {
                if outcome.created {
                    format!("created service {} ({})", s.id, s.name)
                } else {
                    format!("updated service {} ({})", s.id, s.name)
                }
            });
            Ok(())
        }
        other => Err(format!(
            "unknown services subcommand '{other}'; expected list|get|register"
        )),
    }
}

fn cmd_tickets(api_base: &Option<String>, json: bool, args: &[String]) -> Result<(), String> {
    let sub = args
        .first()
        .map(String::as_str)
        .ok_or("usage: one tickets <list|create|set-status> ...")?;
    let rest = &args[1..];
    match sub {
        "list" => {
            let (limit, offset) = paging(rest)?;
            let service_id = flag_value(rest, "--service-id")?;
            let status = match flag_value(rest, "--status")? {
                Some(value) => Some(TicketStatus::from_str(&value).map_err(|_| {
                    format!(
                        "unsupported status '{value}'; expected open|in_progress|resolved|closed"
                    )
                })?),
                None => None,
            };
            let client = client(api_base);
            let page = call(client.list_tickets(service_id.as_deref(), status, limit, offset))?;
            print_value(&page, json, |p| {
                let mut out = format!(
                    "{} ticket(s), showing {} (limit={}, offset={})\n",
                    p.total,
                    p.items.len(),
                    p.limit,
                    p.offset
                );
                for ticket in &p.items {
                    out.push_str(&format!(
                        "  {}  service={}  status={}  {}\n",
                        ticket.ticket_id, ticket.service_id, ticket.status, ticket.created_at
                    ));
                }
                out
            });
            Ok(())
        }
        "create" => {
            let service_id = positional(rest, &["--payload"])
                .ok_or("usage: one tickets create <service-id> --payload <text>")?;
            let payload = flag_value(rest, "--payload")?
                .ok_or("usage: one tickets create <service-id> --payload <text>")?;
            let request = CreateTicketRequest {
                service_id,
                payload,
            };
            let client = client(api_base);
            let ticket = call(client.create_ticket(&request))?;
            print_value(&ticket, json, |t| {
                format!(
                    "created ticket {} (service={}, status={})",
                    t.ticket_id, t.service_id, t.status
                )
            });
            Ok(())
        }
        "set-status" => {
            let ticket_id = positional(rest, &[])
                .ok_or("usage: one tickets set-status <ticket-id> <status>")?;
            let after: Vec<String> = rest
                .iter()
                .skip_while(|arg| *arg != &ticket_id)
                .skip(1)
                .cloned()
                .collect();
            let status_value = after
                .first()
                .ok_or("usage: one tickets set-status <ticket-id> <status>")?;
            let status = TicketStatus::from_str(status_value).map_err(|_| {
                format!(
                    "unsupported status '{status_value}'; expected open|in_progress|resolved|closed"
                )
            })?;
            let client = client(api_base);
            let ticket = call(client.update_ticket_status(&ticket_id, status))?;
            print_value(&ticket, json, |t| {
                format!("ticket {} -> {}", t.ticket_id, t.status)
            });
            Ok(())
        }
        other => Err(format!(
            "unknown tickets subcommand '{other}'; expected list|create|set-status"
        )),
    }
}

fn cmd_resources(api_base: &Option<String>, json: bool, args: &[String]) -> Result<(), String> {
    let sub = args
        .first()
        .map(String::as_str)
        .ok_or("usage: one resources <list|get|upsert|delete> ...")?;
    let rest = &args[1..];
    match sub {
        "list" => {
            let (limit, offset) = paging(rest)?;
            let kind = flag_value(rest, "--kind")?;
            let client = client(api_base);
            let page = call(client.list_resources(kind.as_deref(), limit, offset))?;
            print_value(&page, json, |p| {
                let mut out = format!(
                    "{} resource(s), showing {} (limit={}, offset={})\n",
                    p.total,
                    p.items.len(),
                    p.limit,
                    p.offset
                );
                for resource in &p.items {
                    out.push_str(&format!(
                        "  {}  kind={}  updated {}\n",
                        resource.id, resource.kind, resource.updated_at
                    ));
                }
                out
            });
            Ok(())
        }
        "get" => {
            let resource_id =
                positional(rest, &[]).ok_or("usage: one resources get <resource-id>")?;
            let client = client(api_base);
            let resource = call(client.get_resource(&resource_id))?;
            print_value(&resource, json, |r| {
                format!(
                    "{} (kind={})\ncreated {}  updated {}\ndata: {}",
                    r.id, r.kind, r.created_at, r.updated_at, r.data
                )
            });
            Ok(())
        }
        "upsert" => {
            let id = positional(rest, &["--kind", "--data"])
                .ok_or("usage: one resources upsert <id> --kind <kind> --data '<json>'")?;
            let kind = flag_value(rest, "--kind")?
                .ok_or("usage: one resources upsert <id> --kind <kind> --data '<json>'")?;
            let data_text = flag_value(rest, "--data")?
                .ok_or("usage: one resources upsert <id> --kind <kind> --data '<json>'")?;
            let data: serde_json::Value = serde_json::from_str(&data_text)
                .map_err(|e| format!("invalid --data JSON: {e}"))?;
            let request = UpsertResourceRequest { id, kind, data };
            let client = client(api_base);
            let resource = call(client.upsert_resource(&request))?;
            print_value(&resource, json, |r| {
                format!("upserted {} (kind={})", r.id, r.kind)
            });
            Ok(())
        }
        "delete" => {
            let resource_id =
                positional(rest, &[]).ok_or("usage: one resources delete <resource-id>")?;
            let client = client(api_base);
            call(client.delete_resource(&resource_id))?;
            println!("deleted resource {resource_id}");
            Ok(())
        }
        other => Err(format!(
            "unknown resources subcommand '{other}'; expected list|get|upsert|delete"
        )),
    }
}

fn cmd_sync(api_base: &Option<String>, _json: bool, args: &[String]) -> Result<(), String> {
    let value = positional(args, &[]).ok_or("usage: one sync <instances>")?;
    let instances = value
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("invalid instances '{value}'; expected a non-negative integer"))?;
    let client = client(api_base);
    let count = call(client.sync_count(instances))?;
    println!("workspace synced: {count} instance(s)");
    Ok(())
}

#[cfg(test)]
mod tests {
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
        one_token: Option<String>,
    }

    impl EnvGuard {
        fn install() -> Self {
            let guard = Self {
                xdg: env::var("XDG_CONFIG_HOME").ok(),
                home: env::var("HOME")
                    .ok()
                    .or_else(|| env::var_os("HOME").map(|v| v.to_string_lossy().into_owned())),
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
        let xdg = root.join("xdg");
        env::set_var("XDG_CONFIG_HOME", &xdg);
        env::remove_var("ONE_TOKEN");

        // 无文件无 env：need_token 精确错误文案。
        assert_eq!(
            need_token().unwrap_err(),
            "not logged in; run `one login <username> --password <pw>` (or set ONE_TOKEN)"
        );

        // save -> load 往返：文件内容为原 token，load_token trim 后返回；0600。
        save_token("file-token-123").expect("save_token");
        let path = token_path().expect("token path");
        assert_eq!(path, xdg.join("one").join("token"));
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
        }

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

        let _ = fs::remove_dir_all(&root);
    }
}
