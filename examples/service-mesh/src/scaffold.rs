use dioxus::prelude::*;

/// 全端工程脚手架向导（one CLI 脚手架向导 · Stitch one-dark）。
#[component]
pub fn ScaffoldWizard() -> Element {
    let navigator = use_navigator();
    let mut name = use_signal(|| "my-one-app".to_string());
    let mut desktop = use_signal(|| true);
    let mut mobile = use_signal(|| true);
    let mut web = use_signal(|| false);
    let mut backend = use_signal(|| Backend::Sqlite);
    let mut kit = use_signal(|| Kit::All);
    let mut scaffold_status = use_signal(|| "就绪".to_string());
    let mut copied = use_signal(|| false);

    let command = use_memo(move || {
        let name_val = {
            let n = name.read();
            if n.trim().is_empty() {
                "my-one-app".to_string()
            } else {
                n.trim().to_string()
            }
        };
        let mut plats = Vec::new();
        if *desktop.read() {
            plats.push("desktop");
        }
        if *mobile.read() {
            plats.push("mobile");
        }
        if *web.read() {
            plats.push("web");
        }
        if plats.is_empty() {
            plats.push("desktop");
        }
        let db = match backend() {
            Backend::Sqlite => "--db sqlite".to_string(),
            Backend::Postgres => "--db postgres".to_string(),
            Backend::ClientOnly => "--client-only".to_string(),
        };
        let kit_flag = match kit() {
            Kit::All => " --with all-primitives".to_string(),
            Kit::Forms => " --with forms-kit".to_string(),
            Kit::Basic => String::new(),
        };
        format!(
            "one new {} --platform {} {}{}",
            name_val,
            plats.join(","),
            db,
            kit_flag
        )
    });

    let cmd = command.read().clone();
    let rendered_cmd = cmd.clone();
    let project_name = {
        let n = name.read();
        if n.trim().is_empty() {
            "my-one-app".to_string()
        } else {
            n.trim().to_string()
        }
    };
    let project_name_terminal = project_name.clone();

    let on_copy = move |_| {
        let cmd = cmd.clone();
        spawn(async move {
            crate::workbench::copy_to_clipboard(&cmd).await;
        });
        copied.set(true);
    };
    let on_simulate = move |_| {
        let name = project_name.clone();
        let platforms = match (desktop(), mobile(), web()) {
            (false, false, false) => "desktop".to_string(),
            (d, m, w) => {
                let mut out = Vec::new();
                if d {
                    out.push("desktop");
                }
                if m {
                    out.push("mobile");
                }
                if w {
                    out.push("web");
                }
                out.join(",")
            }
        };
        let backend_label = match backend() {
            Backend::Sqlite => "Axum + SQLite",
            Backend::Postgres => "Axum + Postgres",
            Backend::ClientOnly => "仅客户端渲染",
        };
        let kit_label = match kit() {
            Kit::All => "all-primitives",
            Kit::Forms => "forms-kit",
            Kit::Basic => "basic",
        };
        scaffold_status.set(format!(
            "已生成模拟工程：{name}；平台 {platforms}；{backend_label}；{kit_label}"
        ));
    };

    rsx! {
        main { class: "scaffold-shell",
            // Left CLI commands
            aside { class: "scaffold-side",
                span { class: "field-label", "CLI 子命令" }
                ul { class: "menu-sm",
                    li { class: "menu-item active", span { class: "mono", "one new" } span { "创建工程" } }
                    li { class: "menu-item", span { class: "mono", "one add" } span { "添加原语" } }
                    li { class: "menu-item", span { class: "mono", "one dev" } span { "双端联调" } }
                    li { class: "menu-item", span { class: "mono", "one build" } span { "全端打包" } }
                }
            }

            // Center wizard
            section { class: "scaffold-main",
                header { class: "scaffold-header",
                    div {
                        h1 { "全端工程脚手架向导" }
                        p { "选择目标平台与全栈底座，生成可编辑 Dioxus 工程。" }
                    }
                    ol { class: "steps",
                        li { class: "step active", "命名" }
                        li { class: "step active", "平台" }
                        li { class: "step active", "生成" }
                    }
                }

                article { class: "card scaffold-card",
                    // 1 name
                    div { class: "field",
                        label { class: "field-label", r#for: "project-name", "1. 工程名称 (Crate Name)" }
                        input {
                            id: "project-name",
                            class: "field-input mono",
                            value: "{name}",
                            oninput: move |evt| name.set(evt.value()),
                        }
                    }

                    // 2 platforms
                    div { class: "scaffold-section",
                        span { class: "field-label", "2. 目标运行平台（可多选）" }
                        div { class: "choice-grid",
                            button { class: plat_class_signal(desktop()), r#type: "button", onclick: move |_| desktop.toggle(), "Desktop" }
                            button { class: plat_class_signal(mobile()), r#type: "button", onclick: move |_| mobile.toggle(), "Mobile" }
                            button { class: plat_class_signal(web()), r#type: "button", onclick: move |_| web.toggle(), "Web WASM" }
                        }
                    }

                    // 3 backend
                    div { class: "scaffold-section",
                        span { class: "field-label", "3. 全栈服务端与持久化" }
                        div { class: "choice-grid",
                            button { class: backend_class(backend() == Backend::Sqlite), r#type: "button", onclick: move |_| backend.set(Backend::Sqlite), "Axum + SQLite" }
                            button { class: backend_class(backend() == Backend::Postgres), r#type: "button", onclick: move |_| backend.set(Backend::Postgres), "Axum + Postgres" }
                            button { class: backend_class(backend() == Backend::ClientOnly), r#type: "button", onclick: move |_| backend.set(Backend::ClientOnly), "仅客户端渲染" }
                        }
                    }

                    // 4 kit
                    div { class: "scaffold-section",
                        div { class: "kit-header",
                            span { class: "field-label", "4. 预置 Dioxus 0.7.0 原语套件 (31 类核心 + extended)" }
                            div { class: "kit-presets",
                                button { class: kit_preset(kit() == Kit::All), r#type: "button", onclick: move |_| kit.set(Kit::All), "全量 31 项" }
                                button { class: kit_preset(kit() == Kit::Forms), r#type: "button", onclick: move |_| kit.set(Kit::Forms), "表单套件 (7)" }
                                button { class: kit_preset(kit() == Kit::Basic), r#type: "button", onclick: move |_| kit.set(Kit::Basic), "仅基础" }
                            }
                        }
                        div { class: "prim-grid",
                            {ALL_PRIMS.iter().map(|p| {
                                let on = match kit() { Kit::All => true, Kit::Forms => FORM_PRIMS.contains(p), Kit::Basic => false };
                                rsx! { span { class: prim_chip(on), "{p}" } }
                            })}
                        }
                    }

                    div { class: "scaffold-actions",
                        span { class: "kpi-note", "Dioxus 0.7.0 + one 语义主题 + 31 类核心 + extended 原语选项" }
                        button {
                            class: "btn-primary",
                            r#type: "button",
                            onclick: on_simulate,
                            "模拟执行脚手架"
                        }
                        button {
                            class: "btn-outline",
                            r#type: "button",
                            onclick: move |_| { navigator.push(crate::Route::Templates {}); },
                            "全栈模板"
                        }
                    }
                }
            }

            // Right realtime command + terminal
            aside { class: "scaffold-term",
                span { class: "field-label", "实时生成命令" }
                div { class: "command-bar",
                    code { class: "mono", "{rendered_cmd}" }
                    button { class: "btn-ghost", r#type: "button", aria_label: "复制生成命令", onclick: on_copy, if copied() { "已复制" } else { "复制生成命令" } }
                }
                pre { class: "terminal",
                    code { "✓ 初始化 Cargo Workspace (Dioxus 0.7.0)" }
                    code { "✓ 选择 DaisyUI 4.12 + one 语义主题预设" }
                    code {
                        match kit() {
                            Kit::All => "✓ 选择 31 类核心 + extended dioxus-primitives 原语",
                            Kit::Forms => "✓ 选择表单套件（7 类）",
                            Kit::Basic => "✓ 仅基础组件；可 one add 追加原语",
                        }
                    }
                    code {
                        match backend() {
                            Backend::Sqlite => "数据库选项：SQLite（生成的 starter 不自动写入 Axum #[server]）",
                            Backend::Postgres => "数据库选项：Postgres（生成的 starter 不自动写入 Axum #[server]）",
                            Backend::ClientOnly => "✓ 仅客户端渲染；未配置 Axum + SQLite #[server]",
                        }
                    }
                    code { "→ cd {project_name_terminal} && one dev" }
                }
                p { class: "kpi-note", "{scaffold_status}" }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backend {
    Sqlite,
    Postgres,
    ClientOnly,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kit {
    All,
    Forms,
    Basic,
}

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
    "datepicker",
];

fn plat_class_signal(on: bool) -> &'static str {
    if on {
        "choice active"
    } else {
        "choice"
    }
}
fn backend_class(on: bool) -> &'static str {
    if on {
        "choice active"
    } else {
        "choice"
    }
}
fn kit_preset(on: bool) -> &'static str {
    if on {
        "kit-btn active"
    } else {
        "kit-btn"
    }
}
fn prim_chip(on: bool) -> &'static str {
    if on {
        "badge chip active"
    } else {
        "badge chip"
    }
}
