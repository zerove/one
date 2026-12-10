use dioxus::prelude::*;

use crate::web_ui::{WebSubnav, WebTab};

/// `one Web 组件交互文档` / `one 跨端组件库` 文档。所有条目对应 `ui_components` 31 类核心 + extended。
#[component]
pub fn ComponentDocs() -> Element {
    let mut query = use_signal(String::new);
    let mut category = use_signal(|| "all".to_string());
    let mut selected = use_signal(|| "button".to_string());
    let mut copied = use_signal(|| false);

    let query_value = query().to_lowercase();
    let current_category = category();
    let selected_id = selected();
    let selected_doc = PRIMITIVE_DOCS
        .iter()
        .find(|doc| doc.id == selected_id)
        .copied()
        .unwrap_or(PRIMITIVE_DOCS[0]);
    let visible = PRIMITIVE_DOCS
        .iter()
        .filter(|doc| {
            let query_matches = query_value.is_empty()
                || doc.id.contains(&query_value)
                || doc.title.to_lowercase().contains(&query_value)
                || doc.summary.to_lowercase().contains(&query_value);
            let category_matches = current_category == "all" || doc.category == current_category;
            query_matches && category_matches
        })
        .count();
    let rendered_example = selected_doc.example();
    let rendered_example_view = rendered_example.clone();

    let on_copy = move |_| {
        let text = rendered_example.clone();
        spawn(async move {
            crate::workbench::copy_to_clipboard(&text).await;
        });
        copied.set(true);
    };

    rsx! {
        main { class: "component-docs scaffold-shell",
            aside { class: "scaffold-side",
                span { class: "field-label", "组件分类" }
                div { class: "templates-filters",
                    {CATEGORIES.iter().map(|(id, label)| {
                        let id_value = (*id).to_string();
                        let active = current_category == *id;
                        let class = kit_preset(active);
                        rsx! {
                            button { class, r#type: "button", onclick: move |_| category.set(id_value.clone()), "{label}" }
                        }
                    })}
                }
                p { class: "kpi-note", "{visible} / {PRIMITIVE_DOCS.len()}" }
            }

            section { class: "scaffold-main component-docs-main",
                WebSubnav { active: WebTab::Docs }
                header { class: "scaffold-header",
                    div {
                        h1 { "跨端组件库" }
                        p { "31 类核心 + extended Dioxus 纯展示原语；状态由调用方持有，事件通过 `EventHandler`." }
                    }
                    span { class: "badge", "Dioxus 0.7" }
                }

                div { class: "field",
                    label { class: "field-label", r#for: "component-docs-search", "搜索组件" }
                    input {
                        id: "component-docs-search",
                        class: "field-input",
                        value: "{query}",
                        placeholder: "button / input / table…",
                        oninput: move |evt| { query.set(evt.value()); copied.set(false); },
                    }
                }

                if visible == 0 {
                    div { class: "card empty-state",
                        h2 { "没有匹配的组件" }
                        p { class: "kpi-note", "尝试清空搜索词或切换分类。" }
                    }
                } else {
                    div { class: "prim-grid component-docs-grid",
                        {PRIMITIVE_DOCS.iter().filter(|doc| {
                            let query_matches = query_value.is_empty()
                                || doc.id.contains(&query_value)
                                || doc.title.to_lowercase().contains(&query_value)
                                || doc.summary.to_lowercase().contains(&query_value);
                            let category_matches = current_category == "all" || doc.category == current_category;
                            query_matches && category_matches
                        }).map(|doc| {
                            let id = doc.id.to_string();
                            let active = selected_id == doc.id;
                            let class = if active { "card kpi active" } else { "card kpi" };
                            rsx! {
                                article { class, key: "{doc.id}", onclick: move |_| { selected.set(id.clone()); copied.set(false); },
                                    span { class: "badge", "{doc.category}" }
                                    h2 { "{doc.title}" }
                                    p { class: "kpi-note", "{doc.id}" }
                                    p { "{doc.summary}" }
                                }
                            }
                        })}
                    }
                }
            }

            aside { class: "scaffold-term component-docs-inspector",
                span { class: "field-label", "当前组件" }
                h2 { "{selected_doc.title}" }
                p { class: "kpi-note", "{selected_doc.summary}" }
                section {
                    h3 { "Props" }
                    ul { class: "menu-sm",
                        {selected_doc.props.iter().map(|prop| rsx! { li { class: "menu-item", code { "{prop}" } } })}
                    }
                }
                pre { class: "code-block", code { "{rendered_example_view}" } }
                button { class: "btn-primary", r#type: "button", onclick: on_copy, if copied() { "已复制" } else { "复制示例" } }
            }
        }
    }
}

const CATEGORIES: &[(&str, &str)] = &[
    ("all", "全部"),
    ("basic", "基础"),
    ("forms", "表单"),
    ("data", "数据"),
    ("navigation", "导航"),
    ("overlays", "浮层"),
    ("feedback", "反馈"),
    ("layout", "布局"),
    ("fullstack", "全栈"),
];

#[derive(Clone, Copy)]
struct PrimitiveDoc {
    id: &'static str,
    title: &'static str,
    category: &'static str,
    summary: &'static str,
    props: &'static [&'static str],
    snippet: &'static str,
}

impl PrimitiveDoc {
    fn example(&self) -> String {
        let name = self.title;
        if self.snippet.is_empty() {
            format!("{name} {{}}")
        } else {
            format!("{name} {{ {} }}", self.snippet)
        }
    }
}

const PRIMITIVE_DOCS: &[PrimitiveDoc] = &[
    PrimitiveDoc {
        id: "button",
        title: "Button",
        category: "basic",
        summary: "基础按钮；disabled + onclick.",
        props: &[
            "label: String",
            "disabled: Option<bool>",
            "onclick: Option<EventHandler<MouseEvent>>",
        ],
        snippet: "label: \"扩容\".to_string(), onclick: move |_| {}",
    },
    PrimitiveDoc {
        id: "dropdown",
        title: "Dropdown",
        category: "overlays",
        summary: "受控下拉菜单；open 由调用方保存.",
        props: &[
            "label",
            "items: Vec<String>",
            "open: bool",
            "ontoggle: EventHandler<bool>",
        ],
        snippet: "label: \"更多\".to_string(), items: vec![], open, ontoggle",
    },
    PrimitiveDoc {
        id: "badge",
        title: "Badge",
        category: "basic",
        summary: "状态 / 标签徽章.",
        props: &["label: String"],
        snippet: "label: \"新\".to_string()",
    },
    PrimitiveDoc {
        id: "avatar",
        title: "Avatar",
        category: "basic",
        summary: "头像 + 可选 initials.",
        props: &["label", "initials: Option<String>"],
        snippet: "label: \"Alice\".to_string(), initials: None",
    },
    PrimitiveDoc {
        id: "input",
        title: "Input",
        category: "forms",
        summary: "文本输入；外部 value + oninput.",
        props: &["label", "value", "placeholder", "oninput"],
        snippet: "label: \"名称\".to_string(), value, placeholder: String::new(), oninput",
    },
    PrimitiveDoc {
        id: "select",
        title: "Select",
        category: "forms",
        summary: "受控单选；options + onchange.",
        props: &["label", "value", "options: Vec<String>", "onchange"],
        snippet: "label: \"平台\".to_string(), value, options: vec![], onchange",
    },
    PrimitiveDoc {
        id: "checkbox",
        title: "Checkbox",
        category: "forms",
        summary: "受控 checkbox + onchange.",
        props: &["label", "checked: bool", "onchange"],
        snippet: "label: \"订阅\".to_string(), checked, onchange",
    },
    PrimitiveDoc {
        id: "radio",
        title: "Radio",
        category: "forms",
        summary: "受控 radio + name + onchange.",
        props: &["label", "checked", "name", "onchange"],
        snippet: "label: \"桌面\".to_string(), checked, name: \"target\".to_string(), onchange",
    },
    PrimitiveDoc {
        id: "toggle",
        title: "Toggle",
        category: "forms",
        summary: "受控 toggle + onchange.",
        props: &["label", "checked", "onchange"],
        snippet: "label: \"深色\".to_string(), checked, onchange",
    },
    PrimitiveDoc {
        id: "slider",
        title: "Slider",
        category: "forms",
        summary: "受控 range + min/max + oninput.",
        props: &["label", "value", "min", "max", "oninput"],
        snippet: "label: \"阈值\".to_string(), value, min: None, max: None, oninput",
    },
    PrimitiveDoc {
        id: "datepicker",
        title: "DatePicker",
        category: "forms",
        summary: "受控 date input + onchange.",
        props: &["label", "value", "onchange"],
        snippet: "label: \"日期\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "card",
        title: "Card",
        category: "layout",
        summary: "标题 + children 卡片容器.",
        props: &["title", "children: Element"],
        snippet: "title: \"概览\".to_string(), p { \"内容\" }",
    },
    PrimitiveDoc {
        id: "table",
        title: "Table",
        category: "data",
        summary: "headers + rows 表格.",
        props: &["headers: Vec<String>", "rows: Vec<Vec<String>>"],
        snippet: "headers: vec![], rows: vec![]",
    },
    PrimitiveDoc {
        id: "accordion",
        title: "Accordion",
        category: "layout",
        summary: "受控 accordion + children.",
        props: &["title", "children", "open", "ontoggle"],
        snippet: "title: \"详情\".to_string(), children, open, ontoggle",
    },
    PrimitiveDoc {
        id: "tabs",
        title: "Tabs",
        category: "navigation",
        summary: "受控 tabs + active + onchange.",
        props: &["items: Vec<String>", "active", "onchange"],
        snippet: "items: vec![], active, onchange",
    },
    PrimitiveDoc {
        id: "breadcrumb",
        title: "Breadcrumb",
        category: "navigation",
        summary: "面包屑 items.",
        props: &["items: Vec<String>"],
        snippet: "items: vec![\"首页\".to_string(), \"组件\".to_string()]",
    },
    PrimitiveDoc {
        id: "drawer",
        title: "Drawer",
        category: "overlays",
        summary: "受控 drawer + children.",
        props: &["title", "children", "open", "ontoggle"],
        snippet: "title: \"菜单\".to_string(), children, open, ontoggle",
    },
    PrimitiveDoc {
        id: "modal",
        title: "Modal",
        category: "overlays",
        summary: "受控 modal + children.",
        props: &["title", "children", "open", "ontoggle"],
        snippet: "title: \"确认\".to_string(), children, open, ontoggle",
    },
    PrimitiveDoc {
        id: "tooltip",
        title: "Tooltip",
        category: "overlays",
        summary: "label + tip.",
        props: &["label", "tip"],
        snippet: "label: \"帮助\".to_string(), tip: \"说明\".to_string()",
    },
    PrimitiveDoc {
        id: "toast",
        title: "Toast",
        category: "feedback",
        summary: "状态提示.",
        props: &["message"],
        snippet: "message: \"已保存\".to_string()",
    },
    PrimitiveDoc {
        id: "alert",
        title: "Alert",
        category: "feedback",
        summary: "警示 / 错误.",
        props: &["message"],
        snippet: "message: \"失败\".to_string()",
    },
    PrimitiveDoc {
        id: "loading",
        title: "Loading",
        category: "feedback",
        summary: "加载状态.",
        props: &["label"],
        snippet: "label: \"加载中\".to_string()",
    },
    PrimitiveDoc {
        id: "skeleton",
        title: "Skeleton",
        category: "feedback",
        summary: "骨架屏.",
        props: &[],
        snippet: "",
    },
    PrimitiveDoc {
        id: "commandpalette",
        title: "CommandPalette",
        category: "fullstack",
        summary: "Cmd+K 全局命令面板；query + items + onchoose.",
        props: &["query", "items", "open", "ontoggle", "onquery", "onchoose"],
        snippet: "query, items: vec![], open, ontoggle, onquery, onchoose",
    },
    PrimitiveDoc {
        id: "pagination",
        title: "Pagination",
        category: "fullstack",
        summary: "分页导航；page + total + onchange.",
        props: &["page: u32", "total: u32", "onchange"],
        snippet: "page, total, onchange",
    },
    PrimitiveDoc {
        id: "codeblock",
        title: "CodeBlock",
        category: "fullstack",
        summary: "源码块 + filename/language + oncopy.",
        props: &["code", "language", "filename", "oncopy"],
        snippet: "code: source, language: \"rust\".to_string(), filename: \"main.rs\".to_string(), oncopy",
    },
    PrimitiveDoc {
        id: "emptystate",
        title: "EmptyState",
        category: "fullstack",
        summary: "空状态 + reason + optional action.",
        props: &["message", "detail", "action_label", "onclick"],
        snippet: "message: \"暂无数据\".to_string(), detail: None, action_label: None, onclick: None",
    },
    PrimitiveDoc {
        id: "textarea",
        title: "Textarea",
        category: "fullstack",
        summary: "多行输入 + rows + oninput.",
        props: &["label", "value", "placeholder", "rows", "oninput"],
        snippet: "label: \"说明\".to_string(), value, placeholder: String::new(), rows: None, oninput",
    },
    PrimitiveDoc {
        id: "fileupload",
        title: "FileUpload",
        category: "fullstack",
        summary: "文件拖拽/选择入口 + accept + multiple + onchange.",
        props: &["label", "accept", "multiple", "onchange"],
        snippet: "label: \"上传\".to_string(), accept: None, multiple: None, onchange",
    },
    PrimitiveDoc {
        id: "contextmenu",
        title: "ContextMenu",
        category: "fullstack",
        summary: "右键 / 触发菜单 + items + onchoose.",
        props: &["label", "items", "open", "ontoggle", "onchoose"],
        snippet: "label: \"右键\".to_string(), items: vec![], open, ontoggle, onchoose",
    },
    PrimitiveDoc {
        id: "serveraction",
        title: "ServerAction",
        category: "fullstack",
        summary: "异步按钮；pending + success + onclick.",
        props: &["label", "pending", "success", "onclick"],
        snippet: "label: \"运行体检\".to_string(), pending, success, onclick",
    },
];

fn kit_preset(on: bool) -> &'static str {
    if on {
        "kit-btn active"
    } else {
        "kit-btn"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_all_core_primitives() {
        assert_eq!(PRIMITIVE_DOCS.len(), 31); // 31 类核心；extended 另见 Playground。
        let mut ids = PRIMITIVE_DOCS.iter().map(|doc| doc.id).collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 31);
    }

    #[test]
    fn examples_use_component_names() {
        let date = PRIMITIVE_DOCS
            .iter()
            .find(|doc| doc.id == "datepicker")
            .unwrap();
        assert!(date.example().starts_with("DatePicker {"));
        let skeleton = PRIMITIVE_DOCS
            .iter()
            .find(|doc| doc.id == "skeleton")
            .unwrap();
        assert_eq!(skeleton.example(), "Skeleton {}");
    }
}
