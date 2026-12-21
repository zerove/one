use dioxus::prelude::*;
use ui_components::CommandPalette;

use crate::web_ui::{WebSubnav, WebTab};

/// `one Web 端门户` + `one Web 端门户与演练场`（桌面 + 移动响应式）。
#[component]
pub fn WebPortal() -> Element {
    let navigator = use_navigator();
    let mut preset = use_signal(|| "one".to_string());
    let mut dark = use_signal(|| false);
    let mut palette_open = use_signal(|| false);
    let mut palette_query = use_signal(String::new);
    let mut copied = use_signal(|| false);

    use_future(move || async move {
        let saved = dioxus::document::eval("return localStorage.getItem('one.theme') || 'one';")
            .join::<String>()
            .await
            .unwrap_or_else(|_| "one".to_string());
        let is_dark = saved.ends_with("-dark");
        let saved_preset = if is_dark {
            saved.trim_end_matches("-dark").to_string()
        } else {
            saved
        };
        let saved_preset = match saved_preset.as_str() {
            "one-ocean" | "one-forest" => saved_preset,
            _ => "one".to_string(),
        };
        preset.set(saved_preset.clone());
        dark.set(is_dark);
        apply_theme(&saved_preset, is_dark).await;
    });

    let on_scaffold = move |_| {
        navigator.push(crate::Route::Scaffold {});
    };
    let on_templates = move |_| {
        navigator.push(crate::Route::Templates {});
    };
    let on_docs = move |_| {
        navigator.push(crate::Route::Docs {});
    };
    let on_playground = move |_| {
        navigator.push(crate::Route::Playground {});
    };
    let on_diagnostics = move |_| {
        navigator.push(crate::Route::Diagnostics {});
    };
    let on_workbench = move |_| {
        navigator.push(crate::Route::WorkbenchPage {});
    };
    let on_toggle_theme = move |_| {
        let next_dark = !dark();
        let current_preset = preset();
        dark.set(next_dark);
        spawn(async move {
            apply_theme(&current_preset, next_dark).await;
        });
    };
    let on_preset_change = move |evt: FormEvent| {
        let value = evt.value();
        let current_dark = dark();
        preset.set(value.clone());
        spawn(async move {
            apply_theme(&value, current_dark).await;
        });
    };
    let on_keydown = move |evt: KeyboardEvent| {
        let key = match evt.key() {
            dioxus::html::Key::Character(ch) => ch.to_lowercase(),
            _ => String::new(),
        };
        let modifiers = evt.modifiers();
        if key == "k"
            && (modifiers.contains(dioxus::html::Modifiers::CONTROL)
                || modifiers.contains(dioxus::html::Modifiers::META))
        {
            evt.prevent_default();
            let value = palette_open();
            palette_open.set(!value);
        }
    };
    let on_copy_install = move |_| {
        spawn(async move {
            crate::workbench::copy_to_clipboard("cargo install one-cli && one new web-app").await;
        });
        copied.set(true);
    };

    let command_items = vec![
        "生成工程脚手架".to_string(),
        "查看 31 类核心 + extended 覆盖报告".to_string(),
        "模板库".to_string(),
        "构建诊断".to_string(),
        "运行 API 体检".to_string(),
        "打开工作台".to_string(),
    ];
    let sandbox_code = "let mut count = use_signal(|| 0);\n\nrsx! {\n  button { onclick: move |_| count += 1,\n    \"点击 +1\"\n  }\n  p { \"当前: {count}\" }\n}"
        .to_string();

    rsx! {
        main { class: "web-portal", onkeydown: on_keydown,
            header { class: "web-portal-hero",
                div { class: "web-portal-nav", aria_label: "门户工具栏",
                    div { class: "web-portal-meta",
                        span { class: "badge", "one Web 门户" }
                        span { class: "mono", "Dioxus 0.7 · 多端客户端 + REST 后端" }
                    }
                    div { class: "web-portal-nav-actions",
                        button { id: "cmdk-trigger-btn", class: "btn-outline", r#type: "button", aria_label: "打开全局命令面板 (Cmd+K)", onclick: move |_| palette_open.set(true), "快速检索 ⌘K" }
                        select { id: "brand-preset-select", aria_label: "品牌预设主题", value: "{preset}", onchange: on_preset_change,
                            option { value: "one", "绯红 Crimson" }
                            option { value: "one-ocean", "深海 Ocean" }
                            option { value: "one-forest", "翡翠 Forest" }
                        }
                        button { id: "theme-toggle-btn", class: "btn-outline", r#type: "button", aria_label: "切换明暗模式", aria_pressed: dark().to_string(), onclick: on_toggle_theme,
                            span { id: "theme-toggle-icon", if dark() { "🌙" } else { "☀" } }
                            span { id: "theme-toggle-label", if dark() { "深色" } else { "浅色" } }
                        }
                        button { class: "btn-primary", r#type: "button", onclick: on_scaffold, "立即开始" }
                    }
                }
                WebSubnav { active: WebTab::Portal }

                div { class: "web-portal-hero-grid",
                    div { class: "web-portal-copy",
                        div { class: "web-portal-meta",
                            span { class: "badge", "Dioxus 0.7.0 + DaisyUI 4.12" }
                            span { class: "mono", "SSR 8ms · WASM 1.8 MB" }
                        }
                        h1 { "一套 Rust 代码，全端全栈极速交付" }
                        p { "基于 Dioxus 声明式引擎与 DaisyUI 语义组件体系，零 JS 运行时即可同时编译至 WebAssembly SSR、原生桌面端与移动端应用。" }
                        div { class: "web-portal-actions",
                            button { class: "btn-primary", r#type: "button", onclick: on_playground, "运行在线演练场" }
                            button { class: "btn-outline", r#type: "button", onclick: on_templates, "浏览全栈模板" }
                        }
                        div { class: "command-bar web-portal-install",
                            span { class: "mono", "terminal" }
                            code { class: "mono", "cargo install one-cli && one new web-app" }
                            button { class: "btn-ghost", r#type: "button", aria_label: "复制安装命令", onclick: on_copy_install,
                                if copied() { "已复制" } else { "复制" }
                            }
                        }
                        div { class: "web-portal-stats",
                            span { class: "badge", "31 类核心 + extended 跨端原语" }
                            span { class: "badge", "Desktop · Mobile · Web" }
                            span { class: "badge", "Axum + SQLite" }
                            span { class: "badge", "Rust 1.85+" }
                        }
                    }

                    div { class: "card web-portal-sandbox",
                        div { class: "wb-preview-head",
                            div { class: "wb-brand",
                                span { class: "mono", "演练场预览" }
                                span { class: "badge", "WASM Ready" }
                            }
                            span { class: "kpi-note", "Signal + Server Fn" }
                        }
                        div { class: "web-portal-sandbox-body",
                            div { class: "web-portal-sandbox-code",
                                span { class: "field-label", "src/app.rs" }
                                pre { class: "code-block",
                                    code { "{sandbox_code}" }
                                }
                            }
                            div { class: "web-portal-sandbox-preview",
                                span { class: "field-label", "实时预览" }
                                div { class: "signal-box",
                                    div {
                                        p { class: "kpi-note", "交互计数" }
                                        p { class: "kpi-value", "3" }
                                    }
                                    button { class: "btn-primary", r#type: "button", onclick: on_playground, "打开演练场" }
                                }
                                p { class: "kpi-note", "同一套组件在 Web / Desktop / Mobile 复用。" }
                            }
                        }
                    }
                }
            }

            CommandPalette {
                query: palette_query(),
                items: command_items,
                open: palette_open(),
                ontoggle: move |value| palette_open.set(value),
                onquery: move |value| palette_query.set(value),
                onchoose: move |_| palette_open.set(false),
            }

            section { id: "capabilities", class: "web-portal-section",
                div { class: "scaffold-header",
                    div {
                        h2 { "能力中心" }
                        p { "从脚手架到组件、模板与诊断，一套基座覆盖全栈交付。" }
                    }
                    button { class: "btn-outline", r#type: "button", onclick: on_workbench, "打开工作台" }
                }
                div { class: "tpl-grid web-portal-cards",
                    article { class: "card tpl",
                        span { class: "badge", "CLI" }
                        h3 { "CLI 脚手架" }
                        p { "`one new`, `one add`, `one dev`, `one build`，一条命令生成全栈工程。" }
                        button { class: "btn-ghost", r#type: "button", onclick: on_scaffold, "打开脚手架" }
                    }
                    article { class: "card tpl",
                        span { class: "badge", "UI" }
                        h3 { "跨端组件库" }
                        p { "31 类核心 + extended controlled Dioxus primitives + `EventHandler`，Web/Desktop/Mobile 复用。" }
                        button { class: "btn-ghost", r#type: "button", onclick: on_docs, "查看组件" }
                    }
                    article { class: "card tpl",
                        span { class: "badge", "WASM" }
                        h3 { "在线演练场" }
                        p { "本地 WASM live playground + event log，实时验证组件与状态。" }
                        button { class: "btn-ghost", r#type: "button", onclick: on_playground, "运行演练场" }
                    }
                    article { class: "card tpl",
                        span { class: "badge", "Templates" }
                        h3 { "全栈模板" }
                        p { "commerce / ai-knowledge / saas-console / iot-monitor，开箱即用骨架。" }
                        button { class: "btn-ghost", r#type: "button", onclick: on_templates, "浏览模板" }
                    }
                }
            }

            section { class: "web-portal-section",
                div { class: "scaffold-header",
                    div {
                        h2 { "全栈交付链路" }
                        p { "设计、开发、构建与诊断在同一套 Rust 工作流里闭环。" }
                    }
                }
                div { class: "web-portal-flow",
                    article { class: "card mini",
                        span { class: "field-label", "01" }
                        h3 { "设计对齐" }
                        p { "Stitch 设计系统 + DaisyUI 语义 token，统一视觉语言。" }
                    }
                    article { class: "card mini",
                        span { class: "field-label", "02" }
                        h3 { "跨端实现" }
                        p { "Dioxus 组件一次编写，Web/Desktop/Mobile 共用。" }
                    }
                    article { class: "card mini",
                        span { class: "field-label", "03" }
                        h3 { "全栈联调" }
                        p { "Axum + SQLite + Server Fn，前后端同仓协作。" }
                    }
                    article { class: "card mini",
                        span { class: "field-label", "04" }
                        h3 { "构建诊断" }
                        p { "WASM 体积、SSR 水合、RPC 延迟一页看清。" }
                        button { class: "btn-ghost", r#type: "button", onclick: on_diagnostics, "查看诊断" }
                    }
                }
            }
        }
    }
}

async fn apply_theme(preset: &str, dark: bool) {
    let preset = match preset {
        "one-ocean" | "one-forest" => preset,
        _ => "one",
    };
    let theme = if dark {
        format!("{preset}-dark")
    } else {
        preset.to_string()
    };
    let js = format!(
        "document.documentElement.setAttribute('data-theme', '{theme}');\
         document.documentElement.classList.toggle('dark', {dark});\
         localStorage.setItem('one.theme', '{theme}');"
    );
    let _ = dioxus::document::eval(&js).await;
}
