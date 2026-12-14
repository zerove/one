//! `one` 全端工程 CLI 脚手架向导（不新增第三方依赖）。
//!
//! 脚手架命令（本地）：`new` / `add` / `dev` / `build`，经 `api` 模块接真实后端
//! 的命令（login/logout/me/users/services/tickets/resources/sync）。

mod api;

use std::env;
use std::fs;
use std::process::{Command, ExitCode};

const ALL_PRIMS: &[&str] = &[
    "button",
    "dropdown",
    "badge",
    "avatar",
    "input",
    "select",
    "checkbox",
    "radio",
    "toggle",
    "slider",
    "datepicker",
    "card",
    "table",
    "accordion",
    "tabs",
    "breadcrumb",
    "drawer",
    "modal",
    "tooltip",
    "toast",
    "alert",
    "loading",
    "skeleton",
    "commandpalette",
    "pagination",
    "codeblock",
    "emptystate",
    "textarea",
    "fileupload",
    "contextmenu",
    "serveraction",
];
const FORM_PRIMS: &[&str] = &[
    "input",
    "select",
    "checkbox",
    "radio",
    "toggle",
    "slider",
    "date-picker",
];

#[derive(Clone, Debug, PartialEq, Eq)]
struct NewOptions {
    platforms: Vec<String>,
    db: String,
    kit: String,
    client_only: bool,
    template: String,
    ui: String,
}

impl Default for NewOptions {
    fn default() -> Self {
        Self {
            platforms: vec!["desktop".to_string()],
            db: "sqlite".to_string(),
            kit: "basic".to_string(),
            client_only: false,
            template: "fullstack".to_string(),
            ui: "daisyui".to_string(),
        }
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    // 后端命令组先行分流（解析 --api-base / --json 全局旗标），本地命令保持原样。
    match api::parse_route(args)? {
        api::Route::Backend(backend) => api::run_backend(backend),
        api::Route::Local(argv) => run_local(argv),
    }
}

fn run_local(args: Vec<String>) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print_help();
        return Ok(());
    };
    match command {
        "new" => new_project(
            args.get(1).ok_or("usage: one new <crate-name> [options]")?,
            parse_new_options(args.iter().skip(2).cloned().collect())?,
        ),
        "add" => add_primitive(args.get(1).ok_or("usage: one add <primitive-name>")?),
        "dev" => run_cargo("run", args.iter().skip(1).cloned().collect()),
        "build" => run_cargo("build", args.iter().skip(1).cloned().collect()),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown command '{other}'; run `one help`")),
    }
}

fn print_help() {
    println!("one — 全端工程脚手架向导");
    println!();
    println!("Commands:");
    println!("  one new <crate-name> [--platform desktop,mobile,web] [--db sqlite|postgres|none]");
    println!("       [--with all-primitives|forms-kit|basic] [--client-only] [--template fullstack] [--ui daisyui]");
    println!("  one add <primitive-name>     添加组件 stub 到 src/components");
    println!("  one dev [-- args...]         cargo run");
    println!("  one build [-- args...]       cargo build");
    println!("  one help");
    println!();
    println!("后端命令（经 api-client 调用服务网格 API，全局旗标 --api-base <url> / --json）：");
    println!("  one login <username> [--password <pw>]   登录并保存 token");
    println!("  one logout / one me                       登出 / 查看当前用户");
    println!("  one users|services|tickets|resources ...  用户/服务/工单/资源管理");
    println!("  one sync <instances>                      工作区同步计数");
}

fn parse_new_options(args: Vec<String>) -> Result<NewOptions, String> {
    let mut options = NewOptions::default();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let (flag, inline_value) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") || flag == "-t" => {
                (flag, Some(value.to_string()))
            }
            _ => (arg, None),
        };
        let take_value = |i: &mut usize, flag: &str| -> Result<String, String> {
            if let Some(value) = inline_value.clone() {
                return Ok(value);
            }
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("{flag} requires a value"))
        };
        match flag {
            "--platform" | "--platforms" => {
                let value = take_value(&mut i, flag)?;
                options.platforms = parse_platforms(&value)?;
            }
            "--db" | "--database" => {
                let value = take_value(&mut i, flag)?.trim().to_lowercase();
                match value.as_str() {
                    "sqlite" | "postgres" | "postgresql" => {
                        options.db = if value == "postgresql" {
                            "postgres".to_string()
                        } else {
                            value
                        };
                        options.client_only = false;
                    }
                    "none" | "client" | "client-only" | "clientonly" => {
                        options.db = "none".to_string();
                        options.client_only = true;
                    }
                    _ => {
                        return Err(format!(
                            "unsupported database '{value}'; expected sqlite, postgres, or none"
                        ))
                    }
                }
            }
            "--with" | "--kit" => {
                let value = take_value(&mut i, flag)?.trim().to_lowercase();
                match value.as_str() {
                    "all-primitives" | "all" | "full" => options.kit = "all-primitives".to_string(),
                    "forms-kit" | "forms" => options.kit = "forms-kit".to_string(),
                    "basic" | "none" | "" => options.kit = "basic".to_string(),
                    _ => {
                        return Err(format!(
                        "unsupported kit '{value}'; expected all-primitives, forms-kit, or basic"
                    ))
                    }
                }
            }
            "--client-only" => {
                options.client_only = true;
                options.db = "none".to_string();
            }
            "-t" | "--template" => {
                let value = take_value(&mut i, flag)?.trim().to_lowercase();
                match value.as_str() {
                    "fullstack" | "basic" | "desktop" | "mobile" | "web" | "commerce"
                    | "ai-knowledge" | "saas-console" | "iot-monitor" => options.template = value,
                    _ => return Err(format!("unsupported template '{value}'")),
                }
            }
            "--ui" => {
                let value = take_value(&mut i, flag)?.trim().to_lowercase();
                match value.as_str() {
                    "daisyui" | "one" | "one-dark" | "none" => options.ui = value,
                    _ => return Err(format!("unsupported ui preset '{value}'")),
                }
            }
            _ => return Err(format!("unknown option '{arg}'; run `one help`")),
        }
        i += 1;
    }
    if options.client_only {
        options.db = "none".to_string();
    }
    Ok(options)
}

fn parse_platforms(value: &str) -> Result<Vec<String>, String> {
    let mut platforms = Vec::new();
    for raw in value.split(',') {
        let platform = raw.trim().to_lowercase();
        if platform.is_empty() {
            continue;
        }
        match platform.as_str() {
            "desktop" | "mobile" | "web" => {
                if !platforms.contains(&platform) {
                    platforms.push(platform);
                }
            }
            _ => {
                return Err(format!(
                    "unsupported platform '{platform}'; expected desktop, mobile, web"
                ))
            }
        }
    }
    if platforms.is_empty() {
        platforms.push("desktop".to_string());
    }
    Ok(platforms)
}

fn new_project(name: &str, options: NewOptions) -> Result<(), String> {
    let name = name.trim();
    validate_crate_name(name)?;
    let root = env::current_dir().map_err(|e| e.to_string())?.join(name);
    if root.exists() {
        return Err(format!("destination already exists: {}", root.display()));
    }
    fs::create_dir_all(root.join("src/components")).map_err(|e| e.to_string())?;
    fs::write(
        root.join("Cargo.toml"),
        render_cargo_toml_with_options(name, &options),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        root.join("src/main.rs"),
        render_main_rs_for_options(&options),
    )
    .map_err(|e| e.to_string())?;
    if has_sqlite_backend(&options) {
        fs::write(root.join("src/server.rs"), render_server_rs()).map_err(|e| e.to_string())?;
        // dioxus-server 启动时读取可执行文件旁的 public 目录，缺失会 panic。
        fs::create_dir_all(root.join("public")).map_err(|e| e.to_string())?;
        fs::write(root.join("public/.gitkeep"), "").map_err(|e| e.to_string())?;
    }
    fs::write(
        root.join("src/components.rs"),
        render_components_rs(&options.kit),
    )
    .map_err(|e| e.to_string())?;
    fs::write(root.join("README.md"), render_readme(name, &options)).map_err(|e| e.to_string())?;
    println!("初始化 Cargo Workspace (Dioxus 0.7.0)");
    println!("目标平台：{}", options.platforms.join(","));
    println!("记录 DaisyUI 4.12 + one 语义主题选项（未自动注入前端依赖）");
    match options.kit.as_str() {
        "all-primitives" => {
            println!("选择 31 类核心 + extended one-ui / dioxus-primitives 原语套件")
        }
        "forms-kit" => println!("选择表单套件（7 类）"),
        _ => println!("基础组件套件；可用 `one add <primitive-name>` 添加原语"),
    }
    if options.client_only {
        println!("仅客户端渲染；纯前端构建（已生成 server.rs 时请用默认 server feature 启动后端）");
    } else {
        match options.db.as_str() {
            "sqlite" => {
                println!("数据库选项：SQLite；已生成真实后端 src/server.rs（Axum #[server] + SQLite），`cargo run` 即启动服务端")
            }
            "postgres" => {
                println!("数据库选项：Postgres；生成的 Dioxus starter 尚未自动写入 Axum #[server]")
            }
            _ => println!("未选择服务端数据库"),
        }
    }
    println!("→ cd {name} && one dev");
    Ok(())
}

#[cfg(test)]
fn render_cargo_toml(name: &str) -> String {
    render_cargo_toml_with_options(name, &NewOptions::default())
}

fn render_cargo_toml_with_options(name: &str, options: &NewOptions) -> String {
    let renderer = renderer_feature(options);
    let platforms = options
        .platforms
        .iter()
        .map(|p| format!("\"{p}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let client_only = if options.client_only { "true" } else { "false" };
    // 非纯前端且选 SQLite 时生成真实后端：fullstack 常开，server feature 包裹 Axum/tokio/rusqlite。
    let backend = backend_deps(options);
    format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2021"

[package.metadata.one]
platforms = [{platforms}]
db = "{}"
kit = "{}"
client-only = {client_only}
template = "{}"
ui = "{}"

[dependencies]
{dioxus_line}
{backend}
"#,
        options.db,
        options.kit,
        options.template,
        options.ui,
        dioxus_line = dioxus_dependency_line(renderer, &backend),
        backend = backend,
    )
}

/// 是否生成真实后端（Axum #[server] + SQLite）。纯前端与 postgres 保持占位说明。
fn has_sqlite_backend(options: &NewOptions) -> bool {
    !options.client_only && options.db == "sqlite"
}

fn backend_deps(options: &NewOptions) -> String {
    if !has_sqlite_backend(options) {
        return String::new();
    }
    r#"serde = { version = "1", features = ["derive"] }
axum = { version = "0.8", optional = true }
tokio = { version = "1", features = ["rt-multi-thread", "macros", "net"], optional = true }
rusqlite = { version = "0.43", features = ["bundled"], optional = true }

[features]
default = ["server"]
server = ["dioxus/server", "dep:axum", "dep:tokio", "dep:rusqlite"]
"#
    .to_string()
}

fn dioxus_dependency_line(renderer: &str, backend: &str) -> String {
    let fullstack = if backend.is_empty() {
        ""
    } else {
        ", \"fullstack\""
    };
    format!(
        "dioxus = {{ version = \"0.7\", default-features = false, features = [\"macro\", \"html\", \"signals\", \"hooks\", \"router\", \"document\", \"launch\", \"{renderer}\"{fullstack}] }}"
    )
}

fn renderer_feature(options: &NewOptions) -> &'static str {
    if options.client_only {
        return "web";
    }
    if options.platforms.iter().any(|p| p == "desktop") {
        "desktop"
    } else if options.platforms.iter().any(|p| p == "mobile") {
        "mobile"
    } else if options.platforms.iter().any(|p| p == "web") {
        "web"
    } else {
        "desktop"
    }
}

fn render_components_rs(kit: &str) -> String {
    let selected = match kit {
        "all-primitives" => ALL_PRIMS.to_vec(),
        "forms-kit" => FORM_PRIMS.to_vec(),
        _ => Vec::new(),
    };
    let mut out = String::from("// Components generated by `one`.\n");
    out.push_str("// Add more with `one add <primitive-name>`.\n");
    if kit == "all-primitives" || kit == "forms-kit" {
        out.push_str("// 预置原语：");
        out.push_str(&selected.join(", "));
        out.push('\n');
    }
    out
}

fn render_readme(name: &str, options: &NewOptions) -> String {
    let backend_note = if has_sqlite_backend(options) {
        "\n- backend: Axum `#[server]` + SQLite (`src/server.rs`)，默认 `server` feature；`cargo run` 启动后端，`cargo check --no-default-features` 只验前端\n- env: `APP_DB` 指定 SQLite 路径，`IP`/`PORT` 指定监听地址（默认 127.0.0.1:8080）\n"
    } else if options.db == "postgres" {
        "\n- backend: Postgres 尚未自动生成服务端，见 `one new` 输出说明\n"
    } else {
        "\n- backend: 纯前端（`--client-only`）\n"
    };
    format!(
        "# {name}\n\nDioxus 0.7 cross-platform starter generated by `one`.\n\n- platforms: `{}`\n- db: `{}`\n- kit: `{}`\n- client-only: `{}`\n- template: `{}`\n- ui: `{}`{backend_note}\n```bash\none dev\none build\n```\n",
        options.platforms.join(","),
        options.db,
        options.kit,
        options.client_only,
        options.template,
        options.ui
    )
}

fn render_main_rs() -> &'static str {
    render_main_rs_static()
}

/// 模板主体渲染：fullstack 且带 SQLite 后端时注入 NotesPanel 与双入口 main；
/// 其余组合保持原有纯前端主体（server.rs 仍随 SQLite 后端生成）。
fn render_main_rs_for_options(options: &NewOptions) -> String {
    if options.template == "fullstack" && has_sqlite_backend(options) {
        return render_main_rs_static_with_backend().to_string();
    }
    render_main_rs_with_options(&options.template)
}

fn render_main_rs_with_options(template: &str) -> String {
    match template {
        "commerce" => r#"use dioxus::prelude::*;

mod components;

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut cart_count = use_signal(|| 0);
    let products = ["Dioxus 全端套装", "Axum 服务组件", "SQLite 数据工具"];
    rsx! {
        main { class: "app",
            h1 { "双端电商工作台" }
            section { class: "products",
                {products.iter().map(|product| rsx! { article { class: "card", h2 { "{product}" } p { "可编辑商品卡片" } } })}
            }
            button { onclick: move |_| cart_count += 1, "加入购物车" }
            p { "购物车 {cart_count} 件 · Axum 订单同步适配点" }
        }
    }
}
"#
        .to_string(),
        "ai-knowledge" => r#"use dioxus::prelude::*;

mod components;

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut query = use_signal(String::new);
    let mut answer = use_signal(|| "输入问题，接入流式知识库响应。".to_string());
    rsx! {
        main { class: "app",
            h1 { "AI 本地知识库套件" }
            input { value: "{query}", placeholder: "搜索知识库…", oninput: move |evt| query.set(evt.value()) }
            button { onclick: move |_| answer.set(format!("检索：{}", query())), "流式问答" }
            p { "{answer}" }
            p { class: "muted", "Markdown 渲染 / SSE / 向量检索为适配点；未自动接入外部 RAG 服务。" }
        }
    }
}
"#
        .to_string(),
        "saas-console" => r#"use dioxus::prelude::*;

mod components;

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut selected_tenant = use_signal(|| "acme".to_string());
    rsx! {
        main { class: "app",
            h1 { "SaaS 多租户控制台" }
            nav { aria_label: "breadcrumb", span { "首页 / 租户 / {selected_tenant}" } }
            section { class: "kpi-grid",
                article { class: "card", h2 { "用户" } p { "RBAC / 分页表格" } }
                article { class: "card", h2 { "审计" } p { "JWT 鉴权接入点" } }
            }
            button { onclick: move |_| selected_tenant.set("new-tenant".to_string()), "切换租户" }
        }
    }
}
"#
        .to_string(),
        "iot-monitor" => r#"use dioxus::prelude::*;

mod components;

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut threshold = use_signal(|| 80u32);
    let mut value = use_signal(|| 42u32);
    let over_threshold = value() > threshold();
    rsx! {
        main { class: "app",
            h1 { "实时遥测监控面板" }
            p { "当前指标 {value} · 阈值 {threshold}" }
            if over_threshold { div { class: "alert", "告警：阈值已突破" } }
            button { onclick: move |_| value += 1, "模拟遥测 +1" }
            button { onclick: move |_| threshold += 5, "阈值 +5" }
            p { class: "muted", "Tokio + WebSocket 实时推送适配点。" }
        }
    }
}
"#
        .to_string(),
        _ => render_main_rs().to_string(),
    }
}

fn render_main_rs_static() -> &'static str {
    r#"use dioxus::prelude::*;

mod components;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        main { class: "app",
            h1 { "one 全栈工作台" }
            p { "Dioxus 0.7 + one 语义主题" }
            button { onclick: move |_| count += 1, "扩容实例" }
            p { "当前部署实例 {count}" }
        }
    }
}
"#
}

/// fullstack + SQLite 后端的默认主体（已在生成的空项目中真机验证编译与运行）。
fn render_main_rs_static_with_backend() -> &'static str {
    r##"use dioxus::prelude::*;

mod components;

mod server;

/// 备忘条目：server fn 的请求/响应类型，两端共享。
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
}

fn main() {
    #[cfg(feature = "server")]
    dioxus::LaunchBuilder::server().launch(App);
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        main { class: "app",
            h1 { "one 全栈工作台" }
            p { "Dioxus 0.7 + one 语义主题" }
            button { onclick: move |_| count += 1, "扩容实例" }
            p { "当前部署实例 {count}" }
            NotesPanel {}
        }
    }
}

#[component]
fn NotesPanel() -> Element {
    let mut draft = use_signal(String::new);
    let mut notes = use_resource(move || async move { server::list_notes().await });
    rsx! {
        section { class: "notes",
            h2 { "备忘（SQLite）" }
            match &*notes.read_unchecked() {
                Some(Ok(list)) => rsx! {
                    ul {
                        {list.iter().map(|note| rsx! { li { "{note.title}" } })}
                    }
                },
                Some(Err(_)) => rsx! { p { class: "muted", "后端不可达：请用默认 `server` feature 启动（cargo run）" } },
                None => rsx! { p { class: "muted", "加载中…" } },
            }
            input { value: "{draft}", placeholder: "新备忘标题", oninput: move |evt| draft.set(evt.value()) }
            button {
                onclick: move |_| {
                    let title = draft();
                    spawn(async move {
                        let _ = server::add_note(title).await;
                        draft.set(String::new());
                        notes.restart();
                    });
                },
                "新增备忘"
            }
        }
    }
}
"##
}

/// Axum #[server] 函数 + SQLite 持久化（与生成的 fullstack 主体配套）。
fn render_server_rs() -> &'static str {
    r##"//! Axum #[server] 函数 + SQLite 持久化（由 `one new` 生成）。
//! `server` feature 开启时是真实后端；关闭时只剩客户端 stub，前端仍可独立构建。

use dioxus::prelude::*;

/// SQLite 数据文件路径（环境变量 APP_DB 未设置时用当前目录下 app.db）。
#[cfg(feature = "server")]
fn db_path() -> String {
    std::env::var("APP_DB").unwrap_or_else(|_| "app.db".to_string())
}

/// 打开连接并确保 notes 表存在；每次 server fn 调用开启新连接（脚手架级足够）。
#[cfg(feature = "server")]
fn open_db() -> Result<rusqlite::Connection, String> {
    let conn = rusqlite::Connection::open(db_path()).map_err(|e| e.to_string())?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL)",
        [],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

#[cfg(feature = "server")]
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum NoteError {
    Db(String),
}
#[cfg(not(feature = "server"))]
pub type NoteError = ServerFnError;

#[cfg(feature = "server")]
impl std::fmt::Display for NoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoteError::Db(msg) => write!(f, "database error: {msg}"),
        }
    }
}

#[cfg(feature = "server")]
impl std::error::Error for NoteError {}

#[cfg(feature = "server")]
impl From<String> for NoteError {
    fn from(msg: String) -> Self {
        NoteError::Db(msg)
    }
}

#[cfg(feature = "server")]
impl From<ServerFnError> for NoteError {
    fn from(err: ServerFnError) -> Self {
        NoteError::Db(err.to_string())
    }
}

#[cfg(feature = "server")]
impl dioxus::fullstack::magic::AsStatusCode for NoteError {
    fn as_status_code(&self) -> dioxus::prelude::StatusCode {
        dioxus::prelude::StatusCode::INTERNAL_SERVER_ERROR
    }
}

#[cfg(feature = "server")]
impl From<NoteError> for ServerFnError {
    fn from(err: NoteError) -> Self {
        ServerFnError::ServerError {
            message: err.to_string(),
            code: 500,
            details: None,
        }
    }
}

/// 列出全部备忘（/api/list_notes）。
#[server]
pub async fn list_notes() -> Result<Vec<crate::Note>, NoteError> {
    #[cfg(feature = "server")]
    {
        let conn = open_db()?;
        let mut stmt = conn
            .prepare("SELECT id, title FROM notes ORDER BY id")
            .map_err(|e| NoteError::Db(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(crate::Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                })
            })
            .map_err(|e| NoteError::Db(e.to_string()))?;
        let mut notes = Vec::new();
        for row in rows {
            notes.push(row.map_err(|e| NoteError::Db(e.to_string()))?);
        }
        Ok(notes)
    }
    #[cfg(not(feature = "server"))]
    {
        Err(ServerFnError::ServerError {
            message: "server feature disabled".to_string(),
            code: 500,
            details: None,
        })
    }
}

/// 新增一条备忘并返回完整列表（/api/add_note）。
#[server]
pub async fn add_note(title: String) -> Result<Vec<crate::Note>, NoteError> {
    #[cfg(feature = "server")]
    {
        {
            let conn = open_db()?;
            conn.execute("INSERT INTO notes (title) VALUES (?1)", [&title])
                .map_err(|e| NoteError::Db(e.to_string()))?;
        }
        list_notes().await
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = title;
        Err(ServerFnError::ServerError {
            message: "server feature disabled".to_string(),
            code: 500,
            details: None,
        })
    }
}
"##
}

fn add_primitive(name: &str) -> Result<(), String> {
    let name = name.trim();
    validate_component_name(name)?;
    let root = env::current_dir().map_err(|e| e.to_string())?;
    let src = root.join("src");
    if !src.is_dir() {
        return Err("no src directory; run inside a Rust/Dioxus project".into());
    }
    let components_dir = src.join("components");
    fs::create_dir_all(&components_dir).map_err(|e| e.to_string())?;
    let components_rs = src.join("components.rs");
    if !components_rs.exists() {
        fs::write(&components_rs, "").map_err(|e| e.to_string())?;
    }
    let module = name.replace(['-', ' '], "_").to_lowercase();
    let component = pascal_case(&module);
    let file = components_dir.join(format!("{module}.rs"));
    if file.exists() {
        return Err(format!("component already exists: {}", file.display()));
    }
    fs::write(&file, render_component(&component)).map_err(|e| e.to_string())?;
    let mut mods = fs::read_to_string(&components_rs).unwrap_or_default();
    if !mods.contains(&format!("pub mod {module};")) {
        if !mods.is_empty() && !mods.ends_with('\n') {
            mods.push('\n');
        }
        mods.push_str(&format!("pub mod {module};\n"));
        fs::write(&components_rs, mods).map_err(|e| e.to_string())?;
    }
    let main_rs = src.join("main.rs");
    if main_rs.exists() {
        let mut text = fs::read_to_string(&main_rs).unwrap_or_default();
        if !text.contains("mod components;") {
            text = text.replace(
                "use dioxus::prelude::*;",
                "use dioxus::prelude::*;\n\nmod components;",
            );
            fs::write(&main_rs, text).map_err(|e| e.to_string())?;
        }
    }
    println!("已添加组件 {component}: src/components/{module}.rs");
    Ok(())
}

fn render_component(name: &str) -> String {
    format!(
        r#"use dioxus::prelude::*;

#[component]
pub fn {name}(children: Element) -> Element {{
    rsx! {{ div {{ class: "stitch-primitive", {{children}} }} }}
}}
"#
    )
}

fn run_cargo(subcommand: &'static str, extra_args: Vec<String>) -> Result<(), String> {
    let mut command = Command::new("cargo");
    command.arg(subcommand);
    // 允许 `one dev -- --release` / `one build -- --release` 透传；普通参数也透传。
    let mut args = extra_args;
    if args.first().is_some_and(|a| a == "--") {
        args.remove(0);
    }
    command.args(args);
    let status = command.status().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {subcommand} failed with {status}"))
    }
}

fn validate_crate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("crate name cannot be empty".into());
    }
    if name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err("invalid crate name".into());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphanumeric() {
        return Err("crate name must start with alphanumeric".into());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("crate name only supports [A-Za-z0-9_.-]".into());
    }
    Ok(())
}

fn validate_component_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("component name cannot be empty".into());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ')
    {
        return Err("component name only supports letters/numbers/-/_/space".into());
    }
    Ok(())
}

fn pascal_case(name: &str) -> String {
    name.split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_string()).collect()
    }

    #[test]
    fn render_project_is_real() {
        let cargo = render_cargo_toml("my-app");
        assert!(cargo.contains("name = \"my-app\""));
        assert!(render_main_rs().contains("dioxus::launch"));
    }

    #[test]
    fn sqlite_backend_template_is_real() {
        let options = NewOptions::default();
        assert!(has_sqlite_backend(&options));
        let cargo = render_cargo_toml_with_options("my-app", &options);
        assert!(cargo.contains("\"fullstack\""), "cargo: {cargo}");
        assert!(cargo.contains("default = [\"server\"]"), "cargo: {cargo}");
        assert!(cargo.contains("dep:rusqlite"), "cargo: {cargo}");
        assert!(
            cargo.contains("serde = { version = \"1\""),
            "cargo: {cargo}"
        );
        let main_rs = render_main_rs_for_options(&options);
        assert!(
            main_rs.contains("LaunchBuilder::server()"),
            "main: {main_rs}"
        );
        assert!(main_rs.contains("NotesPanel"), "main: {main_rs}");
        let server_rs = render_server_rs();
        assert!(server_rs.contains("#[server]"), "server: {server_rs}");
        assert!(
            server_rs.contains("rusqlite::Connection"),
            "server: {server_rs}"
        );
        assert!(server_rs.contains("list_notes"), "server: {server_rs}");
        assert!(server_rs.contains("add_note"), "server: {server_rs}");
    }

    #[test]
    fn client_only_and_postgres_have_no_sqlite_backend() {
        let client_only = parse_new_options(args(&["--client-only"])).unwrap();
        assert!(!has_sqlite_backend(&client_only));
        let cargo = render_cargo_toml_with_options("my-app", &client_only);
        assert!(!cargo.contains("dep:rusqlite"), "cargo: {cargo}");
        assert!(!cargo.contains(", \"fullstack\""), "cargo: {cargo}");
        let postgres = parse_new_options(args(&["--db", "postgres"])).unwrap();
        assert!(!has_sqlite_backend(&postgres));
        let cargo = render_cargo_toml_with_options("my-app", &postgres);
        assert!(!cargo.contains("dep:rusqlite"), "cargo: {cargo}");
        // 非 fullstack 模板仍生成纯前端主体，但 server.rs 只归 fullstack+sqlite 后端。
        let commerce = parse_new_options(args(&["-t", "commerce", "--db", "sqlite"])).unwrap();
        assert!(has_sqlite_backend(&commerce));
        assert!(render_main_rs_for_options(&commerce).contains("双端电商工作台"));
    }

    #[test]
    fn parse_scaffold_wizard_options() {
        let options = parse_new_options(args(&[
            "--platform",
            "desktop,mobile,web",
            "--db",
            "sqlite",
            "--with",
            "all-primitives",
        ]))
        .unwrap();
        assert_eq!(options.platforms, vec!["desktop", "mobile", "web"]);
        assert_eq!(options.db, "sqlite");
        assert_eq!(options.kit, "all-primitives");
        let cargo = render_cargo_toml_with_options("my-one-app", &options);
        assert!(cargo.contains("platforms = [\"desktop\", \"mobile\", \"web\"]"));
        assert!(cargo.contains("kit = \"all-primitives\""));
        assert!(!options.client_only);
    }

    #[test]
    fn parse_client_only_and_forms_kit() {
        let options = parse_new_options(args(&["--client-only", "--with", "forms-kit"])).unwrap();
        assert!(options.client_only);
        assert_eq!(options.db, "none");
        assert_eq!(options.kit, "forms-kit");
        let components = render_components_rs(&options.kit);
        assert!(components.contains("date-picker"));
    }

    #[test]
    fn parse_postgres_and_reject_unknown() {
        let options = parse_new_options(args(&["--db", "postgres"])).unwrap();
        assert_eq!(options.db, "postgres");
        assert!(parse_new_options(args(&["--db", "mysql"])).is_err());
        assert!(parse_new_options(args(&["--platform", "watchos"])).is_err());
        assert!(parse_new_options(args(&["--with", "bogus"])).is_err());
    }

    #[test]
    fn fullstack_template_dispatch_renders_distinct_skeletons() {
        let commerce = render_main_rs_with_options("commerce");
        let ai = render_main_rs_with_options("ai-knowledge");
        let saas = render_main_rs_with_options("saas-console");
        let iot = render_main_rs_with_options("iot-monitor");
        assert!(commerce.contains("双端电商工作台") && commerce.contains("购物车"));
        assert!(ai.contains("AI 本地知识库") && ai.contains("流式问答"));
        assert!(saas.contains("SaaS 多租户控制台") && saas.contains("RBAC"));
        assert!(iot.contains("实时遥测监控") && iot.contains("阈值"));
        assert_eq!(render_main_rs_with_options("fullstack"), render_main_rs());
    }

    #[test]
    fn parse_template_alias_and_supported_ids() {
        let options = parse_new_options(args(&["-t", "commerce"])).unwrap();
        assert_eq!(options.template, "commerce");
        let options = parse_new_options(args(&["--template", "ai-knowledge"])).unwrap();
        assert_eq!(options.template, "ai-knowledge");
        assert!(parse_new_options(args(&["--template", "bogus"])).is_err());
    }

    #[test]
    fn thirty_one_primitives_are_declared() {
        assert_eq!(ALL_PRIMS.len(), 31);
        assert_eq!(FORM_PRIMS.len(), 7);
    }

    #[test]
    fn component_names() {
        assert_eq!(pascal_case("date-picker"), "DatePicker");
        assert!(render_component("Button").contains("pub fn Button"));
    }

    #[test]
    fn validation() {
        assert!(validate_crate_name("my-app").is_ok());
        assert!(validate_crate_name("bad name").is_err());
    }

    #[test]
    fn parse_new_options_exact_error_messages_and_aliases() {
        // Missing values: each value-taking flag names itself exactly.
        for (flag, expected) in [
            ("--platform", "--platform requires a value"),
            ("--db", "--db requires a value"),
            ("--with", "--with requires a value"),
            ("--template", "--template requires a value"),
            ("-t", "-t requires a value"),
            ("--ui", "--ui requires a value"),
        ] {
            assert_eq!(
                parse_new_options(args(&[flag])).unwrap_err(),
                expected,
                "flag={flag}"
            );
        }
        // Unknown option: original token echoed, help hint appended.
        assert_eq!(
            parse_new_options(args(&["--bogus"])).unwrap_err(),
            "unknown option '--bogus'; run `one help`"
        );
        assert_eq!(
            parse_new_options(args(&["positional"])).unwrap_err(),
            "unknown option 'positional'; run `one help`"
        );
        // Template/UI errors carry no "expected ..." suffix (unlike db/kit).
        assert_eq!(
            parse_new_options(args(&["--template", "bogus"])).unwrap_err(),
            "unsupported template 'bogus'"
        );
        assert_eq!(
            parse_new_options(args(&["--ui", "bogus"])).unwrap_err(),
            "unsupported ui preset 'bogus'"
        );
        assert_eq!(
            parse_new_options(args(&["--db", "mysql"])).unwrap_err(),
            "unsupported database 'mysql'; expected sqlite, postgres, or none"
        );
        assert_eq!(
            parse_new_options(args(&["--with", "bogus"])).unwrap_err(),
            "unsupported kit 'bogus'; expected all-primitives, forms-kit, or basic"
        );
        // Aliases + `--flag=value` inline form + case/space normalization.
        let opts =
            parse_new_options(args(&["--platforms=web,desktop", "--database=PostgreSQL"])).unwrap();
        assert_eq!(opts.platforms, vec!["web", "desktop"]);
        assert_eq!(opts.db, "postgres");
        assert!(!opts.client_only);
        let opts = parse_new_options(args(&["--kit=ALL", "--db", "NONE"])).unwrap();
        assert_eq!(opts.kit, "all-primitives");
        assert_eq!(opts.db, "none");
        assert!(opts.client_only);
        let opts = parse_new_options(args(&["-t=commerce"])).unwrap();
        assert_eq!(opts.template, "commerce");
        // --kit empty value maps to basic (documented alias branch).
        let opts = parse_new_options(args(&["--with="])).unwrap();
        assert_eq!(opts.kit, "basic");
        // Later --db wins over earlier --client-only (client_only reset).
        let opts = parse_new_options(args(&["--client-only", "--db", "sqlite"])).unwrap();
        assert_eq!(opts.db, "sqlite");
        assert!(!opts.client_only);
    }

    #[test]
    fn parse_platforms_exact_normalization_and_errors() {
        // Dedup preserves first-seen order; case/space normalized.
        assert_eq!(
            parse_platforms(" Web , desktop, WEB, mobile ").unwrap(),
            vec!["web", "desktop", "mobile"]
        );
        // Empty/blank segments are skipped; all-empty falls back to desktop.
        assert_eq!(parse_platforms("").unwrap(), vec!["desktop"]);
        assert_eq!(parse_platforms(" , ,").unwrap(), vec!["desktop"]);
        assert_eq!(
            parse_platforms("watchos").unwrap_err(),
            "unsupported platform 'watchos'; expected desktop, mobile, web"
        );
        // Error echoes the normalized (lowercased) token, not the raw input.
        assert_eq!(
            parse_platforms("Desktop, WatchOS").unwrap_err(),
            "unsupported platform 'watchos'; expected desktop, mobile, web"
        );
    }

    #[test]
    fn validate_names_exact_error_messages() {
        assert_eq!(
            validate_crate_name("").unwrap_err(),
            "crate name cannot be empty"
        );
        assert_eq!(validate_crate_name(".").unwrap_err(), "invalid crate name");
        assert_eq!(validate_crate_name("..").unwrap_err(), "invalid crate name");
        assert_eq!(
            validate_crate_name("a/b").unwrap_err(),
            "invalid crate name"
        );
        assert_eq!(
            validate_crate_name("a\\b").unwrap_err(),
            "invalid crate name"
        );
        assert_eq!(
            validate_crate_name("-app").unwrap_err(),
            "crate name must start with alphanumeric"
        );
        assert_eq!(
            validate_crate_name("bad name").unwrap_err(),
            "crate name only supports [A-Za-z0-9_.-]"
        );
        assert!(validate_crate_name("a.b_c-1").is_ok());
        assert_eq!(
            validate_component_name("").unwrap_err(),
            "component name cannot be empty"
        );
        assert_eq!(
            validate_component_name("bad/name").unwrap_err(),
            "component name only supports letters/numbers/-/_/space"
        );
        assert!(validate_component_name("My Comp-1_x").is_ok());
    }

    #[test]
    fn renderer_and_readme_exact_selection() {
        // renderer_feature precedence: client-only > desktop > mobile > web.
        let mut opts = NewOptions {
            platforms: vec!["web".into(), "mobile".into()],
            ..Default::default()
        };
        assert_eq!(renderer_feature(&opts), "mobile");
        opts.platforms = vec!["web".into()];
        assert_eq!(renderer_feature(&opts), "web");
        opts.client_only = true;
        opts.platforms = vec!["desktop".into()];
        assert_eq!(renderer_feature(&opts), "web");
        opts.client_only = false;
        opts.platforms = vec!["bogus".into()];
        assert_eq!(renderer_feature(&opts), "desktop");
        // README backend note follows the same sqlite/postgres/client split.
        let sqlite = NewOptions::default();
        assert!(render_readme("app", &sqlite).contains("src/server.rs"));
        let pg = parse_new_options(args(&["--db", "postgres"])).unwrap();
        assert!(render_readme("app", &pg).contains("Postgres 尚未自动生成服务端"));
        let client = parse_new_options(args(&["--client-only"])).unwrap();
        let readme = render_readme("app", &client);
        assert!(readme.contains("纯前端（`--client-only`）"));
        assert!(readme.starts_with("# app\n"));
    }

    #[test]
    fn run_local_usage_and_unknown_exact() {
        assert_eq!(
            run_local(args(&["new"])).unwrap_err(),
            "usage: one new <crate-name> [options]"
        );
        assert_eq!(
            run_local(args(&["add"])).unwrap_err(),
            "usage: one add <primitive-name>"
        );
        assert_eq!(
            run_local(args(&["bogus"])).unwrap_err(),
            "unknown command 'bogus'; run `one help`"
        );
        // Option errors surface before any filesystem work in `new`.
        assert_eq!(
            run_local(args(&["new", "app", "--db", "mysql"])).unwrap_err(),
            "unsupported database 'mysql'; expected sqlite, postgres, or none"
        );
    }
}
