use api_client::HttpApiClient;
use dioxus::prelude::*;
use ui_components::BrandMark;

/// 全栈工作台（one 全栈工作台 · Stitch one-dark 三栏布局）。
#[component]
pub fn Workbench() -> Element {
    let navigator = use_navigator();
    let mut count = use_signal(|| 12);
    let mut sync_status = use_signal(|| "就绪".to_string());
    let client = use_context::<Signal<HttpApiClient>>().read().clone();
    let module = use_signal(|| Module::Ui);
    let mut desktop_view = use_signal(|| true);
    let mut show_server_code = use_signal(|| false);
    let cli_command = "one new my-app --platform web,desktop,mobile --db sqlite";

    let module_title = match module() {
        Module::Ui => "one-ui · 跨端统一组件原语",
        Module::Server => "one-server · Axum REST API",
        Module::Sync => "one-sync · 跨端实时状态同步",
        Module::Router => "one-router · 全端统一路由与深链",
    };
    let module_desc = match module() {
        Module::Ui => {
            "基于 DaisyUI 语义类名与 Tailwind Token，一套 rsx! 声明自动适配桌面端与移动端。"
        }
        Module::Server => "通过 api-client 调用 Axum REST API，类型契约由 shared-types 统一约束。",
        Module::Sync => "基于 Dioxus Signal 与 WebSocket 增量补丁，桌面与移动端毫秒级状态一致。",
        Module::Router => "一套枚举路由表同时驱动 Web History、桌面端多窗口与移动端原生栈导航。",
    };

    let on_sync = move |_| {
        let client_snapshot = client.clone();
        spawn(async move {
            let next = count() + 1;
            match client_snapshot.sync_count(next).await {
                Ok(synced) => {
                    count.set(synced);
                    sync_status.set(format!("已同步 SQLite：{synced}"));
                }
                Err(error) => {
                    if error.is_unauthorized() {
                        crate::auth::force_logout_on_unauthorized();
                    }
                    sync_status.set(format!("同步失败：{error}"));
                }
            }
        });
    };
    let mut copied = use_signal(|| false);
    let on_copy = move |_| {
        let cmd = cli_command.to_string();
        spawn(async move {
            copy_to_clipboard(&cmd).await;
        });
        copied.set(true);
    };

    rsx! {
        div { class: "wb-root",
            header { class: "wb-top",
                BrandMark { brand: "one".to_string(), children: rsx! { span { class: "badge", "v0.6.2" } } }
                nav { class: "wb-nav",
                    a { class: "wb-link active", href: "/workbench", "能力中心" }
                    a { class: "wb-link", href: "/docs", "组件库" }
                    a { class: "wb-link", href: "/templates", "全栈模板" }
                    a { class: "wb-link", href: "/scaffold", "CLI 脚手架" }
                }
                div { class: "wb-actions",
                    span { class: "badge", "dx serve · 14ms" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| { navigator.push(crate::Route::Docs {}); }, "查看文档" }
                    button { class: "btn-primary", r#type: "button", onclick: move |_| { navigator.push(crate::Route::Scaffold {}); }, "生成工程脚手架" }
                }
            }

            main { class: "wb-grid",
                aside { class: "wb-left",
                    span { class: "field-label", "核心全栈能力" }
                    ul { class: "menu-sm",
                        {module_button(Module::Ui, "one-ui", "32", module, )}
                        {module_button(Module::Server, "one-server", "RPC", module, )}
                        {module_button(Module::Sync, "one-sync", "WS", module, )}
                        {module_button(Module::Router, "one-router", "Nav", module, )}
                    }
                    div { class: "wb-targets",
                        span { class: "field-label", "目标编译产物" }
                        article { class: "card mini",
                            span { class: "kpi-note", "Desktop (macOS/Win)" }
                            span { class: "mono", "4.2 MB" }
                        }
                        article { class: "card mini",
                            span { class: "kpi-note", "Mobile (iOS/Android)" }
                            span { class: "mono", "3.8 MB" }
                        }
                    }
                }

                section { class: "wb-center",
                    header { class: "wb-center-head",
                        div {
                            h1 { "{module_title}" }
                            p { "{module_desc}" }
                        }
                        div { class: "seg",
                            button { class: if desktop_view() { "active" } else { "" }, r#type: "button", onclick: move |_| desktop_view.set(true), "桌面端" }
                            button { class: if !desktop_view() { "active" } else { "" }, r#type: "button", onclick: move |_| desktop_view.set(false), "移动端" }
                        }
                    }

                    article { class: "card wb-preview",
                        div { class: "wb-preview-head",
                            span { class: "badge", "Signal 已连接" }
                            span { class: "mono", "POST /api/workspace/sync" }
                            span { class: "mono", if desktop_view() { "1280px · Desktop" } else { "390px · Mobile" } }
                        }
                        div { class: "wb-preview-body",
                            div {
                                h2 { "全栈实时信号计数演练" }
                                p { "点击右侧按钮触发 use_signal 更新，并通过 REST API 同步至后端存储。" }
                            }
                            div { class: "signal-box",
                                div {
                                    span { class: "field-label", "当前部署实例" }
                                    span { class: "kpi-value", "{count}" }
                                }
                                button { class: "btn-primary", r#type: "button", onclick: on_sync, "扩容实例" }
                            }
                        }
                    }

                    div { class: "cmd-bar",
                        span { class: "mono", "{cli_command}" }
                        button { class: "btn-ghost", r#type: "button", aria_label: "复制 CLI 命令", onclick: on_copy, if copied() { "已复制" } else { "复制 CLI 命令" } }
                    }

                    div { class: "tpl-grid",
                        article { class: "card tpl",
                            h3 { "双端电商工作台模板" }
                            p { class: "kpi-note", "Desktop + iOS + Android" }
                            p { "内置 DaisyUI 响应式壳层、离线缓存与 Axum 订单同步。" }
                            button {
                                class: "btn-primary",
                                r#type: "button",
                                onclick: move |_| { navigator.push(crate::Route::Templates {}); },
                                "使用模板"
                            }
                        }
                        article { class: "card tpl",
                            h3 { "AI 本地知识库套件" }
                            p { class: "kpi-note", "Desktop + Mobile + Vector" }
                            p { "集成流式 REST/SSE 响应、Markdown 渲染与端侧检索（示例）。" }
                            button {
                                class: "btn-outline",
                                r#type: "button",
                                onclick: move |_| { navigator.push(crate::Route::Templates {}); },
                                "预览结构"
                            }
                        }
                    }
                }

                aside { class: "wb-right",
                    h2 { "全栈源码检查器" }
                    span { class: "badge", "src/main.rs" }
                    div { class: "seg small",
                        button { class: if !show_server_code() { "active" } else { "" }, r#type: "button", onclick: move |_| show_server_code.set(false), "rsx! 组件" }
                        button { class: if show_server_code() { "active" } else { "" }, r#type: "button", onclick: move |_| show_server_code.set(true), "REST 接口" }
                    }
                    if show_server_code() {
                        pre { class: "code-block",
                            code { "POST /api/workspace/sync" }
                            code { "client.sync_count(instances).await -> Result<u32, ApiError>" }
                            code { "api-server -> CoreEngine::sync_count -> SQLite" }
                            code { "契约类型：shared-types::WorkspaceSyncResult" }
                        }
                    } else {
                        pre { class: "code-block",
                            code { "#[component]" }
                            code { "pub fn InstanceCard() -> Element;" }
                            code { "let mut count = use_signal(|| 12);" }
                            code { "// onclick -> sync_count(instances + 1).await" }
                        }
                    }
                    p { class: "kpi-note", "{sync_status}" }
                    article { class: "card mini",
                        h3 { "DaisyUI 主题变量映射" }
                        p { class: "mono", "--p (primary) #95002A" }
                        p { class: "mono", "--s (secondary) #006399" }
                        p { class: "mono", "--rounded-btn 8px" }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Module {
    Ui,
    Server,
    Sync,
    Router,
}

fn module_button(
    target: Module,
    label: &'static str,
    meta: &'static str,
    mut module: Signal<Module>,
) -> Element {
    let active = module() == target;
    rsx! {
        li {
            button {
                class: if active { "menu-item active" } else { "menu-item" },
                r#type: "button",
                onclick: move |_| module.set(target),
                span { class: "mono", "{label}" }
                span { class: "badge", "{meta}" }
            }
        }
    }
}

pub(crate) async fn copy_to_clipboard(text: &str) {
    let js = format!("navigator.clipboard.writeText({})", js_quote(text));
    if let Err(e) = dioxus::document::eval(&js).await {
        tracing::warn!("copy_to_clipboard eval failed: {e}");
    }
}

/// 对剪贴板文本做双引号 JS 字符串字面量转义（Dioxus eval 走 `new Function`，
/// 不是 inline `<script>`，`</script>` 不会 breakout；仍转义 `<` 作纵深防御）。
/// 调用方须知：`text` 当前仅来自静态常量与用户自填输入，不得喂不可信的跨用户
/// 共享文本；转义完备性（引号/反斜杠/行终止符/C0 控制符/U+2028/U+2029）只是
/// 防线之一，最后保险是调用方白名单。
fn js_quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::js_quote;

    #[test]
    fn js_quote_escapes_breakout_and_controls() {
        assert_eq!(js_quote("plain"), "\"plain\"");
        assert_eq!(js_quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(js_quote("line\n\r\t"), "\"line\\n\\r\\t\"");
        assert_eq!(js_quote("a\u{2028}b\u{2029}c"), "\"a\\u2028b\\u2029c\"");
        assert_eq!(js_quote("</script><!--"), "\"\\u003c/script>\\u003c!--\"");
        assert_eq!(
            js_quote("nul\0esc\u{1b}del\u{7f}"),
            "\"nul\\u0000esc\\u001bdel\\u007f\""
        );
        // payload 必须关在字符串字面量内，不能逃逸到引号外执行。
        assert_eq!(js_quote("\");alert(1)//"), "\"\\\");alert(1)//\"");
    }
}
