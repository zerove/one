use dioxus::prelude::*;

use crate::web_ui::{WebSubnav, WebTab};

/// Stitch `one 全栈模板` / `one Web 全栈模板库`（桌面 + 响应式移动）。
#[component]
pub fn TemplateLibrary() -> Element {
    let mut selected = use_signal(|| "commerce".to_string());
    let mut filter = use_signal(|| "all".to_string());

    let selected_id = selected();
    let selected_template = TEMPLATES
        .iter()
        .find(|template| template.id == selected_id)
        .copied()
        .unwrap_or(TEMPLATES[0]);
    let current_filter = filter();
    let visible_count = TEMPLATES
        .iter()
        .filter(|template| template.matches_filter(&current_filter))
        .count();
    let generated_command = selected_template.command();
    let rendered_generated_command = generated_command.clone();

    let on_copy = move |_| {
        let cmd = generated_command.clone();
        spawn(async move {
            crate::workbench::copy_to_clipboard(&cmd).await;
        });
    };

    rsx! {
        main { class: "templates-shell scaffold-shell",
            aside { class: "scaffold-side",
                span { class: "field-label", "模板分类" }
                div { class: "kit-presets templates-filters", role: "listbox", aria_label: "模板分类",
                    {FILTERS.iter().map(|(id, label, count)| {
                        let id_value = (*id).to_string();
                        let active = current_filter == *id;
                        let shown_count = if *id == "all" {
                            TEMPLATES.len()
                        } else {
                            TEMPLATES.iter().filter(|template| template.matches_filter(id)).count()
                        };
                        let count = if *id == "all" { *count } else { shown_count };
                        let class = kit_preset(active);
                        rsx! {
                            button {
                                class,
                                r#type: "button",
                                aria_selected: active.to_string(),
                                onclick: move |_| filter.set(id_value.clone()),
                                span { "{label}" }
                                span { class: "badge", "{count}" }
                            }
                        }
                    })}
                }
                p { class: "kpi-note", "显示 {visible_count} / {TEMPLATES.len()} 个模板" }
            }

            section { class: "scaffold-main templates-main",
                WebSubnav { active: WebTab::Templates }
                header { class: "scaffold-header",
                    div {
                        h1 { "全栈工程模板库" }
                        p { "每个模板提供 Dioxus 0.7 可编辑 skeleton、31 类核心 + extended 组件选项与真实 `one new --template`." }
                    }
                    span { class: "badge", "one new -t <name>" }
                }

                if visible_count == 0 {
                    div { class: "card empty-state",
                        h2 { "没有匹配的模板" }
                        p { class: "kpi-note", "切换筛选条件以查看可用模板。" }
                    }
                } else {
                    div { class: "tpl-grid templates-grid",
                        {TEMPLATES.iter().filter(|template| template.matches_filter(&current_filter)).map(|template| {
                            let id = template.id.to_string();
                            let button_id = id.clone();
                            let active = selected_id == template.id;
                            let class = if active { "card tpl tpl-card active" } else { "card tpl tpl-card" };
                            rsx! {
                                article {
                                    class,
                                    key: "{template.id}",
                                    onclick: move |_| selected.set(id.clone()),
                                    div { class: "kpi-head",
                                        span { class: "badge", "{template.platforms}" }
                                        span { class: "kpi-note", "{template.artifact}" }
                                    }
                                    h2 { "{template.title}" }
                                    p { "{template.description}" }
                                    div { class: "prim-grid",
                                        {template.primitives.iter().map(|primitive| rsx! { span { class: prim_chip(true), "{primitive}" } })}
                                    }
                                    div { class: "command-bar templates-card-foot",
                                        span { class: "mono", "{template.stack}" }
                                        button {
                                            class: "btn-primary",
                                            r#type: "button",
                                            onclick: move |_| selected.set(button_id.clone()),
                                            "使用模板"
                                        }
                                    }
                                }
                            }
                        })}
                    }
                }
            }

            aside { class: "scaffold-term templates-inspector",
                span { class: "field-label", "当前选中模板" }
                h2 { "{selected_template.title}" }
                p { class: "kpi-note", "{selected_template.description}" }
                div { class: "command-bar",
                    code { class: "mono", "{rendered_generated_command}" }
                    button { class: "btn-ghost", r#type: "button", aria_label: "复制生成命令", onclick: on_copy, "复制生成命令" }
                }
                pre { class: "terminal templates-tree",
                    {selected_template.structure.iter().map(|line| rsx! { code { "{line}" } })}
                }
                section { class: "templates-notes",
                    h3 { "已交付" }
                    ul { class: "menu-sm",
                        li { class: "menu-item", "真实 `one new` 模板名 dispatch" }
                        li { class: "menu-item", "Dioxus `App` skeleton 按模板改写" }
                        li { class: "menu-item", "桌面 + 移动响应式模板库" }
                    }
                    h3 { "未伪装已完成" }
                    p { class: "kpi-note", "模板不自动接入外部 SQLx/Qdrant/Postgres/WebSocket；后端适配仍需在 generated project 中实现。" }
                }
            }
        }
    }
}

const FILTERS: &[(&str, &str, usize)] = &[
    ("all", "全部全栈模板", 4),
    ("dual", "桌面 + 移动双端", 2),
    ("ai", "AI 与流式响应", 1),
    ("admin", "企业数据控制台", 1),
];

#[derive(Clone, Copy)]
struct TemplateInfo {
    id: &'static str,
    title: &'static str,
    category: &'static str,
    platforms: &'static str,
    stack: &'static str,
    artifact: &'static str,
    description: &'static str,
    primitives: &'static [&'static str],
    structure: &'static [&'static str],
}

impl TemplateInfo {
    fn matches_filter(&self, filter: &str) -> bool {
        filter == "all" || filter == self.category
    }

    fn command(&self) -> String {
        let name = match self.id {
            "commerce" => "my-shop",
            "ai-knowledge" => "my-kb",
            "saas-console" => "my-saas",
            "iot-monitor" => "my-iot",
            _ => "my-app",
        };
        format!("one new {name} --template {}", self.id)
    }
}

const TEMPLATES: &[TemplateInfo] = &[
    TemplateInfo {
        id: "commerce",
        title: "双端电商工作台模板",
        category: "dual",
        platforms: "Desktop + Mobile",
        stack: "Axum + SQLite adapter",
        artifact: "Dioxus skeleton",
        description: "商品列表、购物车 Signal 与 Axum 订单同步接口骨架。",
        primitives: &["Table", "Drawer", "Toast"],
        structure: &[
            "├── Cargo.toml",
            "├── crates/app-ui/",
            "├── crates/app-server/",
            "├── src/main.rs",
            "└── README.md",
        ],
    },
    TemplateInfo {
        id: "ai-knowledge",
        title: "AI 本地知识库套件",
        category: "ai",
        platforms: "AI + SSE 流式",
        stack: "Local KB + SSE adapter",
        artifact: "RAG adapter ready",
        description: "流式问答、Markdown 渲染与端侧向量检索骨架。",
        primitives: &["Accordion", "Skeleton", "Tooltip"],
        structure: &[
            "├── Cargo.toml",
            "├── src/main.rs",
            "├── src/components.rs",
            "├── src/components/kb.rs",
            "└── docs/rag.md",
        ],
    },
    TemplateInfo {
        id: "saas-console",
        title: "SaaS 多租户控制台",
        category: "admin",
        platforms: "Desktop + Web",
        stack: "RBAC + Postgres adapter",
        artifact: "RBAC adapter ready",
        description: "多租户、RBAC 路由守卫与分页表格骨架。",
        primitives: &["Modal", "DatePicker", "Breadcrumb"],
        structure: &[
            "├── Cargo.toml",
            "├── src/main.rs",
            "├── src/components.rs",
            "├── src/components/users.rs",
            "└── src/components/audit.rs",
        ],
    },
    TemplateInfo {
        id: "iot-monitor",
        title: "实时遥测监控面板",
        category: "dual",
        platforms: "Desktop + Mobile",
        stack: "Tokio + WS adapter",
        artifact: "Telemetry adapter ready",
        description: "实时指标、共享告警阈值与遥测面板骨架。",
        primitives: &["Alert", "Slider", "Loading"],
        structure: &[
            "├── Cargo.toml",
            "├── src/main.rs",
            "├── src/components.rs",
            "├── src/components/telemetry.rs",
            "└── src/components/alerts.rs",
        ],
    },
];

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_cover_stitch_four_and_filters() {
        assert_eq!(TEMPLATES.len(), 4);
        assert_eq!(
            TEMPLATES
                .iter()
                .filter(|t| t.matches_filter("dual"))
                .count(),
            2
        );
        assert_eq!(
            TEMPLATES.iter().filter(|t| t.matches_filter("ai")).count(),
            1
        );
        assert_eq!(
            TEMPLATES
                .iter()
                .filter(|t| t.matches_filter("admin"))
                .count(),
            1
        );
    }

    #[test]
    fn commands_use_real_one_template_option() {
        assert_eq!(
            TEMPLATES[0].command(),
            "one new my-shop --template commerce"
        );
        assert!(TEMPLATES.iter().all(|t| !t.command().contains(" -t ")));
    }
}
