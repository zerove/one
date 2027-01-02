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
                        p { "Dioxus 纯展示原语（跨 Web/Desktop/Mobile），对齐 Stitch 设计目录；状态由调用方持有，事件通过 `EventHandler`." }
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
        summary: "按钮变体：primary/secondary/ghost/danger/with-icon/icon；支持 size(sm/md/lg)/loading/disabled；可选 component_id 覆盖定位 id。",
        props: &[
            "label: String",
            "disabled: Option<bool>",
            "loading: Option<bool>",
            "variant: Option<String>",
            "icon: Option<String>",
            "size: Option<String>",
            "onclick: Option<EventHandler<MouseEvent>>",
            "class: Option<String>",
            "component_id",
        ],
        snippet: "label: \"执行\".to_string(), variant: Some(\"primary\".to_string()), size: Some(\"md\".to_string()), onclick: Some(EventHandler::new(|_| {}))",
    },
    PrimitiveDoc {
        id: "dropdown",
        title: "Dropdown",
        category: "overlays",
        summary: "受控下拉菜单；open 由调用方保存，支持 disabled。",
        props: &[
            "label",
            "items: Vec<String>",
            "open: bool",
            "ontoggle: EventHandler<bool>",
            "disabled",
            "component_id",
        ],
        snippet: "label: \"更多\".to_string(), items: vec![], open, ontoggle",
    },
    PrimitiveDoc {
        id: "badge",
        title: "Badge",
        category: "basic",
        summary: "状态/标签徽章；支持 status/success/warning/error/info/numeric/dot，可选 component_id。",
        props: &["label: String", "variant: Option<String>", "count: Option<u32>", "dot: Option<bool>", "aria_label: Option<String>", "component_id"],
        snippet: "label: \"warning\".to_string(), variant: Some(\"warning\".to_string())",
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
        summary: "文本输入；受控 value + oninput，支持 error/disabled/readonly/description，可选 component_id 覆盖定位 id。",
        props: &[
            "label",
            "value",
            "placeholder",
            "oninput",
            "id",
            "disabled",
            "readonly",
            "required",
            "error",
            "description",
            "icon",
            "input_type",
            "class",
            "component_id",
        ],
        snippet: "label: \"名称\".to_string(), value, placeholder: \"请输入\".to_string(), oninput, error: None, description: None",
    },
    PrimitiveDoc {
        id: "select",
        title: "Select",
        category: "forms",
        summary: "受控下拉选择；支持 placeholder/error/disabled/readonly/required/description/multiple，可选 component_id 覆盖定位 id。",
        props: &[
            "label",
            "value",
            "options: Vec<String>",
            "onchange",
            "id",
            "disabled",
            "readonly",
            "required",
            "multiple",
            "placeholder",
            "error",
            "description",
            "class",
            "component_id",
        ],
        snippet: "label: \"平台\".to_string(), value, options: vec![\"web\".to_string()], onchange, placeholder: Some(\"请选择\".to_string())",
    },
    PrimitiveDoc {
        id: "checkbox",
        title: "Checkbox",
        category: "forms",
        summary: "受控 checkbox + onchange；支持 description/disabled/required，可选 component_id 覆盖测试定位 id。",
        props: &["label", "checked: bool", "onchange", "id", "disabled", "required", "description", "class", "component_id"],
        snippet: "label: \"订阅\".to_string(), checked, onchange, description: Some(\"可选说明\".to_string())",
    },
    PrimitiveDoc {
        id: "radio",
        title: "Radio",
        category: "forms",
        summary: "受控 radio + name + onchange；支持 description/disabled，可选 component_id 覆盖测试定位 id。",
        props: &["label", "checked", "name", "onchange", "id", "disabled", "description", "class", "component_id"],
        snippet: "label: \"桌面\".to_string(), checked, name: \"target\".to_string(), onchange, description: None",
    },
    PrimitiveDoc {
        id: "toggle",
        title: "Toggle",
        category: "forms",
        summary: "受控 toggle + onchange；支持 description/disabled，可选 component_id 覆盖定位 id。",
        props: &["label", "checked", "onchange", "id", "disabled", "description", "class", "component_id"],
        snippet: "label: \"深色\".to_string(), checked, onchange, description: None",
    },
    PrimitiveDoc {
        id: "slider",
        title: "Slider",
        category: "forms",
        summary: "受控 range + min/max + oninput；可选 component_id 覆盖定位 id。",
        props: &["label", "value", "min", "max", "oninput", "component_id"],
        snippet: "label: \"阈值\".to_string(), value, min: None, max: None, oninput",
    },
    PrimitiveDoc {
        id: "datepicker",
        title: "DatePicker",
        category: "forms",
        summary: "受控 date input + onchange，支持 disabled/readonly。",
        props: &["label", "value", "onchange", "id", "disabled", "readonly", "required", "min", "max", "error", "description", "component_id"],
        snippet: "label: \"日期\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "card",
        title: "Card",
        category: "layout",
        summary: "卡片容器；支持 elevated/action/interactive、subtitle/actions/onclick，可选 component_id 覆盖定位 id。",
        props: &[
            "title",
            "children: Element",
            "variant",
            "subtitle",
            "actions",
            "onclick",
            "class",
            "component_id",
        ],
        snippet: "title: \"概览\".to_string(), variant: Some(\"elevated\".to_string()), p { \"内容\" }",
    },
    PrimitiveDoc {
        id: "table",
        title: "Table",
        category: "data",
        summary: "表格；支持 caption/empty/排序/行选择与 density(comfortable/compact)，支持 disabled。",
        props: &[
            "headers: Vec<String>",
            "rows: Vec<Vec<String>>",
            "caption",
            "empty_message",
            "selected_rows",
            "ontoggle_row",
            "onsort",
            "density",
            "id",
            "disabled",
            "component_id",
        ],
        snippet: "headers: vec![\"列\".to_string()], rows: vec![], empty_message: Some(\"暂无数据\".to_string())",
    },
    PrimitiveDoc {
        id: "accordion",
        title: "Accordion",
        category: "layout",
        summary: "受控 accordion + children，可选 component_id 覆盖定位 id。",
        props: &["title", "children", "open", "ontoggle", "id", "class", "disabled", "description", "variant", "component_id"],
        snippet: "title: \"详情\".to_string(), children, open, ontoggle",
    },
    PrimitiveDoc {
        id: "tabs",
        title: "Tabs",
        category: "navigation",
        summary: "受控 tabs + active + onchange；支持 disabled、panels/icons 与 variant(with-icon)，可选 component_id 覆盖定位 id。",
        props: &["items: Vec<String>", "active", "onchange", "id", "disabled", "variant", "panels", "icons", "component_id"],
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
        summary: "受控 drawer + children，支持 disabled。",
        props: &["title", "children", "open", "ontoggle", "disabled", "component_id"],
        snippet: "title: \"菜单\".to_string(), children, open, ontoggle",
    },
    PrimitiveDoc {
        id: "modal",
        title: "Modal",
        category: "overlays",
        summary: "受控 modal；支持 size(sm/md/lg)、非模态(non_modal)、关闭按钮与可选 actions，支持 disabled。",
        props: &[
            "title",
            "children",
            "open",
            "ontoggle",
            "actions",
            "close_label",
            "size",
            "non_modal",
            "disabled",
            "component_id",
        ],
        snippet: "title: \"确认\".to_string(), children, open, ontoggle, size: Some(\"md\".to_string())",
    },
    PrimitiveDoc {
        id: "tooltip",
        title: "Tooltip",
        category: "overlays",
        summary: "label + tip，可选 component_id 覆盖定位 id。",
        props: &["label", "tip", "component_id"],
        snippet: "label: \"帮助\".to_string(), tip: \"说明\".to_string()",
    },
    PrimitiveDoc {
        id: "action-sheet",
        title: "ActionSheet",
        category: "overlays",
        summary: "受控动作面板：items + onchoose/ontoggle；open=false 不渲染，支持 disabled。",
        props: &["title: String", "items: Vec<String>", "open: bool", "onchoose", "ontoggle", "disabled", "component_id"],
        snippet: "title: \"选择操作\".to_string(), items: vec![\"编辑\".to_string()], open, onchoose, ontoggle",
    },
    PrimitiveDoc {
        id: "confirm-dialog",
        title: "ConfirmDialog",
        category: "overlays",
        summary: "受控确认对话框：支持 destructive 与自定义取消文案，支持 disabled 防重入。",
        props: &["title", "description", "confirm_label", "cancel_label", "open", "destructive", "ontoggle", "onconfirm", "disabled", "component_id"],
        snippet: "title: \"删除\".to_string(), description: \"不可恢复\".to_string(), confirm_label: \"确认\".to_string(), open, ontoggle, onconfirm",
    },
    PrimitiveDoc {
        id: "tour",
        title: "Tour",
        category: "overlays",
        summary: "分步引导：受控 current/open，支持上一步/下一步/完成与 onfinish，支持 disabled。",
        props: &["steps: Vec<String>", "current", "open", "onchange", "ontoggle", "onfinish", "disabled", "component_id"],
        snippet: "steps: vec![\"第一步\".to_string()], current, open, onchange, ontoggle, onfinish: None",
    },
    PrimitiveDoc {
        id: "toast",
        title: "Toast",
        category: "feedback",
        summary: "状态提示：default/info/success/warning/error，支持 actions/可关闭与 disabled。",
        props: &["message", "title", "variant", "actions", "onclose", "disabled", "component_id"],
        snippet: "message: \"已保存\".to_string(), title: None, variant: Some(\"success\".to_string()), actions: None, onclose: None",
    },
    PrimitiveDoc {
        id: "alert",
        title: "Alert",
        category: "feedback",
        summary: "警示/错误；支持 title/variant/actions/onclose 与 disabled。",
        props: &["message", "title", "variant", "actions", "onclose", "disabled", "component_id"],
        snippet: "message: \"失败\".to_string(), variant: Some(\"error\".to_string())",
    },
    PrimitiveDoc {
        id: "loading",
        title: "Loading",
        category: "feedback",
        summary: "加载状态，可选 component_id。",
        props: &["label", "component_id"],
        snippet: "label: \"加载中\".to_string()",
    },
    PrimitiveDoc {
        id: "skeleton",
        title: "Skeleton",
        category: "feedback",
        summary: "骨架屏，可选 component_id。",
        props: &["component_id"],
        snippet: "",
    },
    PrimitiveDoc {
        id: "banner",
        title: "Banner",
        category: "feedback",
        summary: "页面横幅：title/message/status + actions/onclose，支持 disabled（禁用关闭）。",
        props: &["title", "message", "status", "actions", "onclose", "disabled", "component_id"],
        snippet: "message: \"系统维护中\".to_string(), status: Some(\"warning\".to_string())",
    },
    PrimitiveDoc {
        id: "notification-center",
        title: "NotificationCenter",
        category: "feedback",
        summary: "通知中心：items/unread_count + open/ontoggle/onclear，支持 disabled。",
        props: &["items: Vec<String>", "unread_count", "open: bool", "ontoggle", "onclear", "disabled", "component_id"],
        snippet: "items: vec![\"新消息\".to_string()], unread_count: Some(1), open, ontoggle",
    },
    PrimitiveDoc {
        id: "empty-permission",
        title: "EmptyPermission",
        category: "feedback",
        summary: "无权限空状态：title/description/action_label + onclick，支持 disabled。",
        props: &["title", "description", "action_label", "onclick", "disabled", "component_id"],
        snippet: "title: Some(\"无权限\".to_string()), description: None, action_label: None, onclick: None",
    },
    PrimitiveDoc {
        id: "result-view",
        title: "ResultView",
        category: "feedback",
        summary: "结果页：title/description/status + actions，可选 component_id。",
        props: &["title", "description", "status", "actions", "component_id"],
        snippet: "title: \"提交成功\".to_string(), status: Some(\"success\".to_string())",
    },
    PrimitiveDoc {
        id: "countdown",
        title: "Countdown",
        category: "feedback",
        summary: "倒计时：remaining_seconds + label，可选 component_id。",
        props: &["remaining_seconds: u64", "label", "component_id"],
        snippet: "remaining_seconds: 90, label: Some(\"剩余\".to_string())",
    },
    PrimitiveDoc {
        id: "permission-matrix",
        title: "PermissionMatrix",
        category: "feedback",
        summary: "权限矩阵：roles/permissions/grants + ontoggle，支持 disabled。",
        props: &["roles: Vec<String>", "permissions: Vec<String>", "grants: Vec<String>", "ontoggle", "aria_label", "disabled", "component_id"],
        snippet: "roles, permissions, grants, ontoggle",
    },
    PrimitiveDoc {
        id: "verification-badge",
        title: "VerificationBadge",
        category: "feedback",
        summary: "验证徽标：label/status，可选 component_id。",
        props: &["label", "status", "component_id"],
        snippet: "label: \"已验证\".to_string(), status: Some(\"success\".to_string())",
    },
    PrimitiveDoc {
        id: "pricing-card",
        title: "PricingCard",
        category: "feedback",
        summary: "定价卡片：title/price/features/cta + featured/onclick，支持 disabled。",
        props: &["title", "price", "period", "description", "features: Vec<String>", "cta_label", "featured", "onclick", "disabled", "component_id"],
        snippet: "title: \"Pro\".to_string(), price: \"¥99\".to_string(), features: vec![]",
    },
    PrimitiveDoc {
        id: "affix",
        title: "Affix",
        category: "feedback",
        summary: "吸附容器：children + sticky/offset，可选 component_id。",
        props: &["children", "sticky", "offset", "component_id"],
        snippet: "children, sticky: Some(true), offset: Some(\"0px\".to_string())",
    },
    PrimitiveDoc {
        id: "watermark",
        title: "Watermark",
        category: "feedback",
        summary: "水印容器：text + children，可选 class/component_id。",
        props: &["children", "text", "class", "component_id"],
        snippet: "text: \"CONFIDENTIAL\".to_string(), children",
    },
    PrimitiveDoc {
        id: "image-preview",
        title: "ImagePreview",
        category: "feedback",
        summary: "图片预览：受控 open/src/alt + ontoggle，支持 disabled。",
        props: &["src", "alt", "open: bool", "ontoggle", "disabled", "component_id"],
        snippet: "src: \"/img.png\".to_string(), alt: \"预览\".to_string(), open, ontoggle",
    },
    PrimitiveDoc {
        id: "device-frame-switcher",
        title: "DeviceFrameSwitcher",
        category: "feedback",
        summary: "设备框切换：frames/active + onchange，支持 disabled。",
        props: &["frames: Vec<String>", "active", "onchange", "aria_label", "disabled", "component_id"],
        snippet: "frames: vec![\"Desktop\".to_string()], active, onchange",
    },
    PrimitiveDoc {
        id: "audio-player",
        title: "AudioPlayer",
        category: "feedback",
        summary: "音频播放器：src + label，可选 component_id。",
        props: &["src", "label", "component_id"],
        snippet: "src: \"/audio.mp3\".to_string(), label: Some(\"示例\".to_string())",
    },
    PrimitiveDoc {
        id: "video-player",
        title: "VideoPlayer",
        category: "feedback",
        summary: "视频播放器：src + title/poster，可选 component_id。",
        props: &["src", "title", "poster", "component_id"],
        snippet: "src: \"/video.mp4\".to_string(), title: Some(\"演示\".to_string())",
    },
    PrimitiveDoc {
        id: "qr-code",
        title: "QrCode",
        category: "feedback",
        summary: "二维码：value + size/aria_label，可选 component_id。",
        props: &["value", "size", "aria_label", "component_id"],
        snippet: "value: \"https://one.local\".to_string(), size: Some(128)",
    },
    PrimitiveDoc {
        id: "pull-to-refresh",
        title: "PullToRefresh",
        category: "feedback",
        summary: "下拉刷新容器：children + refreshing + onrefresh，支持 disabled。",
        props: &["children", "refreshing: bool", "onrefresh", "disabled", "component_id"],
        snippet: "refreshing: false, onrefresh, children",
    },
    PrimitiveDoc {
        id: "swipe-action",
        title: "SwipeAction",
        category: "feedback",
        summary: "滑动操作：content/actions + open/ontoggle/onchoose，支持 disabled。",
        props: &["content", "actions: Vec<String>", "open: bool", "ontoggle", "onchoose", "disabled", "component_id"],
        snippet: "content: \"消息\".to_string(), actions: vec![\"删除\".to_string()], open, ontoggle, onchoose",
    },
    PrimitiveDoc {
        id: "infinite-scroll",
        title: "InfiniteScroll",
        category: "feedback",
        summary: "无限滚动：items/loading/has_more + onloadmore，支持 disabled。",
        props: &["items: Vec<String>", "loading: bool", "has_more: bool", "onloadmore", "aria_label", "disabled", "component_id"],
        snippet: "items, loading: false, has_more: true, onloadmore",
    },
    PrimitiveDoc {
        id: "virtual-list",
        title: "VirtualList",
        category: "feedback",
        summary: "虚拟列表：items + item_height/height/scroll_top，可选 component_id。",
        props: &["items: Vec<String>", "item_height", "height", "scroll_top", "aria_label", "component_id"],
        snippet: "items, item_height: Some(32), height: Some(240)",
    },
    PrimitiveDoc {
        id: "signature",
        title: "Signature",
        category: "feedback",
        summary: "签名板：label + onclear，支持 disabled。",
        props: &["label", "onclear", "disabled", "component_id"],
        snippet: "label: Some(\"签名\".to_string()), onclear: None",
    },
    PrimitiveDoc {
        id: "cropper",
        title: "Cropper",
        category: "feedback",
        summary: "裁剪器：src/alt + 受控 value(CropRect) + onchange，支持 disabled。",
        props: &["src", "alt", "value: CropRect", "onchange", "disabled", "component_id"],
        snippet: "src: \"/img.png\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "transfer",
        title: "Transfer",
        category: "feedback",
        summary: "穿梭框：left/right + onmove_left/onmove_right，支持 disabled。",
        props: &["left: Vec<String>", "right: Vec<String>", "onmove_left", "onmove_right", "aria_label", "disabled", "component_id"],
        snippet: "left, right, onmove_left, onmove_right",
    },
    PrimitiveDoc {
        id: "commandpalette",
        title: "CommandPalette",
        category: "fullstack",
        summary: "Cmd+K 全局命令面板；query + items + onchoose，支持 disabled。",
        props: &["query", "items", "open", "ontoggle", "onquery", "onchoose", "disabled", "component_id"],
        snippet: "query, items: vec![], open, ontoggle, onquery, onchoose",
    },
    PrimitiveDoc {
        id: "pagination",
        title: "Pagination",
        category: "navigation",
        summary: "分页导航：page + total + onchange，支持 disabled。",
        props: &["page: u32", "total: u32", "onchange", "aria_label", "class", "page_size", "total_items", "summary", "variant", "max_visible", "disabled", "component_id"],
        snippet: "page, total, onchange",
    },
    PrimitiveDoc {
        id: "codeblock",
        title: "CodeBlock",
        category: "fullstack",
        summary: "源码块 + filename/language + oncopy，支持 disabled。",
        props: &["code", "language", "filename", "oncopy", "disabled", "component_id"],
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
        summary: "多行输入 + rows + oninput；可选 component_id 覆盖定位 id。",
        props: &["label", "value", "placeholder", "rows", "oninput", "component_id"],
        snippet: "label: \"说明\".to_string(), value, placeholder: String::new(), rows: None, oninput",
    },
    PrimitiveDoc {
        id: "fileupload",
        title: "FileUpload",
        category: "fullstack",
        summary: "文件拖拽/选择入口 + accept + multiple + onchange，支持 disabled/readonly。",
        props: &["label", "accept", "multiple", "onchange", "id", "disabled", "readonly", "required", "error", "description", "component_id"],
        snippet: "label: \"上传\".to_string(), accept: None, multiple: None, onchange",
    },
    PrimitiveDoc {
        id: "contextmenu",
        title: "ContextMenu",
        category: "fullstack",
        summary: "右键 / 触发菜单 + items + onchoose，支持 disabled。",
        props: &["label", "items", "open", "ontoggle", "onchoose", "disabled", "component_id"],
        snippet: "label: \"右键\".to_string(), items: vec![], open, ontoggle, onchoose",
    },
    PrimitiveDoc {
        id: "serveraction",
        title: "ServerAction",
        category: "fullstack",
        summary: "异步按钮；pending + success + onclick，支持 disabled（pending 时阻止重复触发）。",
        props: &["label", "pending", "success", "onclick", "disabled", "component_id"],
        snippet: "label: \"运行体检\".to_string(), pending, success, onclick",
    },
    PrimitiveDoc {
        id: "progress",
        title: "Progress",
        category: "feedback",
        summary: "进度条；value/max + 可选 label，可选 component_id 覆盖定位 id。",
        props: &["value: u32", "max: u32", "label: Option<String>", "id", "class", "description", "variant", "aria_label", "component_id"],
        snippet: "value: 60, max: 100, label: Some(\"60%\".to_string())",
    },
    PrimitiveDoc {
        id: "numberinput",
        title: "NumberInput",
        category: "forms",
        summary: "数字输入：value + min/max/step + onchange，支持 disabled/readonly。",
        props: &["label", "value: i64", "min", "max", "step", "onchange", "disabled", "readonly", "component_id"],
        snippet: "label: \"数量\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "divider",
        title: "Divider",
        category: "layout",
        summary: "分割线；可选 label/vertical；可选 component_id 覆盖定位 id。",
        props: &["label: Option<String>", "vertical: Option<bool>", "component_id"],
        snippet: "label: Some(\"或\".to_string()), vertical: None",
    },
    PrimitiveDoc {
        id: "navbar",
        title: "Navbar",
        category: "navigation",
        summary: "顶部导航栏；受控 items/active + onchange，支持 disabled。",
        props: &["brand", "items: Vec<String>", "active", "onchange", "actions", "disabled", "component_id"],
        snippet: "brand: \"one\".to_string(), items, active, onchange",
    },
    PrimitiveDoc {
        id: "sidebar",
        title: "Sidebar",
        category: "navigation",
        summary: "侧边导航；items + active + onchange，支持 disabled。",
        props: &["items: Vec<String>", "active", "title", "onchange", "disabled", "component_id"],
        snippet: "items: vec![\"概览\".to_string()], active, onchange",
    },
    PrimitiveDoc {
        id: "stat",
        title: "Stat",
        category: "data",
        summary: "指标卡；label + value + delta.",
        props: &["label", "value", "delta: Option<String>"],
        snippet: "label: \"请求数\".to_string(), value: \"128\".to_string(), delta: None",
    },
    PrimitiveDoc {
        id: "kbd",
        title: "Kbd",
        category: "data",
        summary: "键盘快捷键展示；可选 component_id 覆盖定位 id。",
        props: &["keys: Vec<String>", "component_id"],
        snippet: "keys: vec![\"Ctrl\".to_string(), \"K\".to_string()]",
    },
    PrimitiveDoc {
        id: "calendar",
        title: "Calendar",
        category: "forms",
        summary: "日期选择/日历：受控 value/month + onchange/onmonthchange，支持 disabled/readonly。",
        props: &["value", "month", "onchange", "onmonthchange", "disabled", "readonly", "component_id"],
        snippet: "value, month: None, onchange, onmonthchange: None",
    },
    PrimitiveDoc {
        id: "rating",
        title: "Rating",
        category: "forms",
        summary: "评分：受控 value/max + onchange，支持 disabled/readonly 与 aria_label。",
        props: &["value: u32", "max", "aria_label", "onchange", "disabled", "readonly", "component_id"],
        snippet: "value, max: Some(5), onchange",
    },
    PrimitiveDoc {
        id: "form-field",
        title: "FormField",
        category: "forms",
        summary: "表单字段容器：label/help/error/required，错误时 role=alert，可选 component_id。",
        props: &["label", "help", "error", "required", "children", "component_id"],
        snippet: "label: \"邮箱\".to_string(), help: Some(\"用于登录\".to_string()), children",
    },
    PrimitiveDoc {
        id: "otp-input",
        title: "OtpInput",
        category: "forms",
        summary: "验证码输入：受控 value + length + onchange，支持 disabled/readonly。",
        props: &["value", "length", "disabled", "readonly", "onchange", "component_id"],
        snippet: "value, length: Some(6), onchange",
    },
    PrimitiveDoc {
        id: "password-strength",
        title: "PasswordStrength",
        category: "forms",
        summary: "密码强度提示：按 min_length/字符类别计算 level 与 checklist，仅作提示。",
        props: &["value", "min_length", "component_id"],
        snippet: "value: \"Abc123!@\".to_string(), min_length: Some(8)",
    },
    PrimitiveDoc {
        id: "search-bar",
        title: "SearchBar",
        category: "forms",
        summary: "搜索输入：受控 value + oninput/onclear，支持 disabled/readonly，空值/有值切换 variant。",
        props: &["value", "placeholder", "oninput", "onclear", "disabled", "readonly", "component_id"],
        snippet: "value, placeholder: \"搜索...\".to_string(), oninput, onclear: None",
    },
    PrimitiveDoc {
        id: "tag-input",
        title: "TagInput",
        category: "forms",
        summary: "标签输入：受控 tags/value，支持回车/按钮添加与移除，支持 disabled/readonly。",
        props: &["tags", "value", "placeholder", "oninput", "onadd", "onremove", "disabled", "readonly", "component_id"],
        snippet: "tags, value, oninput, onadd, onremove",
    },
    PrimitiveDoc {
        id: "avatar-group",
        title: "AvatarGroup",
        category: "forms",
        summary: "头像组：names + max，超出显示 +N，可选 component_id。",
        props: &["names: Vec<String>", "max", "component_id"],
        snippet: "names: vec![\"Alice\".to_string()], max: Some(4)",
    },
    PrimitiveDoc {
        id: "date-range-picker",
        title: "DateRangePicker",
        category: "forms",
        summary: "日期范围选择：受控 start/end + onstart/onend，支持 disabled/readonly。",
        props: &["start: String", "end: String", "onstart", "onend", "label_start", "label_end", "disabled", "readonly", "component_id"],
        snippet: "start, end, onstart, onend",
    },
    PrimitiveDoc {
        id: "time-picker",
        title: "TimePicker",
        category: "forms",
        summary: "时间输入：受控 value + onchange，支持 disabled/readonly/required/error/description。",
        props: &["label", "value", "onchange", "id", "disabled", "readonly", "required", "error", "description", "component_id"],
        snippet: "label: \"时间\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "stepper-input",
        title: "StepperInput",
        category: "forms",
        summary: "步进输入：受控 value + min/max/step + onchange，支持 disabled/readonly。",
        props: &["label", "value: i64", "min", "max", "step", "onchange", "disabled", "readonly", "component_id"],
        snippet: "label: \"数量\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "credit-card-input",
        title: "CreditCardInput",
        category: "forms",
        summary: "信用卡号输入：受控 value + onchange，展示品牌，支持 disabled/readonly。",
        props: &["label", "value", "onchange", "disabled", "readonly", "component_id"],
        snippet: "label: \"卡号\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "cron-picker",
        title: "CronPicker",
        category: "forms",
        summary: "Cron 表达式编辑：受控 value + onchange，支持 disabled/readonly 与预设。",
        props: &["value", "onchange", "aria_label", "disabled", "readonly", "component_id"],
        snippet: "value, onchange",
    },
    PrimitiveDoc {
        id: "env-editor",
        title: "EnvEditor",
        category: "forms",
        summary: "环境变量编辑器：受控 items(key,value) + onchange，支持 disabled/readonly。",
        props: &["items: Vec<(String, String)>", "onchange", "disabled", "readonly", "component_id"],
        snippet: "items, onchange",
    },
    PrimitiveDoc {
        id: "color-picker",
        title: "ColorPicker",
        category: "forms",
        summary: "颜色选择：受控 value + onchange，支持 disabled/readonly。",
        props: &["label", "value", "onchange", "disabled", "readonly", "component_id"],
        snippet: "label: \"颜色\".to_string(), value, onchange",
    },
    PrimitiveDoc {
        id: "rich-text-editor",
        title: "RichTextEditor",
        category: "forms",
        summary: "富文本编辑：受控 value + onchange，支持 disabled/readonly。",
        props: &["value", "onchange", "placeholder", "disabled", "readonly", "component_id"],
        snippet: "value, onchange, placeholder: Some(\"输入...\".to_string())",
    },
    PrimitiveDoc {
        id: "prompt-input",
        title: "PromptInput",
        category: "forms",
        summary: "提示词输入：受控 value + oninput/onsubmit，支持 pending/disabled。",
        props: &["value", "placeholder", "pending: bool", "oninput", "onsubmit", "disabled", "component_id"],
        snippet: "value, pending: false, oninput, onsubmit",
    },
    PrimitiveDoc {
        id: "cascade-select",
        title: "CascadeSelect",
        category: "forms",
        summary: "级联选择：受控主/次值 + onchange_primary/onchange_secondary，支持 disabled/readonly。",
        props: &["options: Vec<(String, Vec<String>)>", "value_primary", "value_secondary", "onchange_primary", "onchange_secondary", "disabled", "readonly", "component_id"],
        snippet: "options, value_primary, value_secondary, onchange_primary, onchange_secondary",
    },
    PrimitiveDoc {
        id: "address-picker",
        title: "AddressPicker",
        category: "forms",
        summary: "地址选择：受控 value + regions + onchange，支持 disabled/readonly。",
        props: &["value", "regions: Vec<String>", "onchange", "label", "disabled", "readonly", "component_id"],
        snippet: "value, regions, onchange",
    },
    PrimitiveDoc {
        id: "mention",
        title: "Mention",
        category: "forms",
        summary: "提及输入：受控 value/open + suggestions + oninput/onchoose/ontoggle，支持 disabled/readonly。",
        props: &["value", "suggestions: Vec<String>", "open: bool", "oninput", "onchoose", "ontoggle", "disabled", "readonly", "component_id"],
        snippet: "value, suggestions, open, oninput, onchoose, ontoggle",
    },
    PrimitiveDoc {
        id: "carousel",
        title: "Carousel",
        category: "data",
        summary: "轮播/横滑内容：items + active + onchange，支持 disabled。",
        props: &["items: Vec<String>", "active: usize", "onchange", "aria_label", "disabled", "component_id"],
        snippet: "items: vec![], active: 0, onchange",
    },
    PrimitiveDoc {
        id: "page-header",
        title: "PageHeader",
        category: "navigation",
        summary: "页面头部：title/description/badge/actions/onback，支持 disabled。",
        props: &["title", "description", "badge", "actions", "onback", "disabled", "component_id"],
        snippet: "title: \"页面\".to_string(), description: None, badge: None, actions: None, onback: None",
    },
    PrimitiveDoc {
        id: "bottom-nav",
        title: "BottomNav",
        category: "navigation",
        summary: "底部导航：受控 items/active + onchange，支持 disabled。",
        props: &["items: Vec<String>", "active", "onchange", "disabled", "component_id"],
        snippet: "items: vec![\"首页\".to_string()], active, onchange",
    },
    PrimitiveDoc {
        id: "anchor",
        title: "Anchor",
        category: "navigation",
        summary: "锚点导航：items(id,label) + active，可选 aria_label/component_id。",
        props: &["items: Vec<(String, String)>", "active", "aria_label", "component_id"],
        snippet: "items: vec![(\"a\".to_string(), \"A\".to_string())], active: None",
    },
    PrimitiveDoc {
        id: "app-shell",
        title: "AppShell",
        category: "navigation",
        summary: "应用壳：sidebar/header/children/footer 插槽组合，可选 component_id。",
        props: &["sidebar", "header", "children", "footer", "component_id"],
        snippet: "sidebar, header, children, footer: None",
    },
    PrimitiveDoc {
        id: "back-top",
        title: "BackTop",
        category: "navigation",
        summary: "回到顶部按钮：label + onclick，支持 disabled。",
        props: &["label", "onclick", "disabled", "component_id"],
        snippet: "label: Some(\"回到顶部\".to_string()), onclick",
    },
    PrimitiveDoc {
        id: "filter-bar",
        title: "FilterBar",
        category: "navigation",
        summary: "筛选栏：filters/active/query + onchange/oninput，支持 disabled/readonly。",
        props: &["filters: Vec<String>", "active", "query", "onchange", "oninput", "disabled", "readonly", "component_id"],
        snippet: "filters, active, query, onchange, oninput",
    },
    PrimitiveDoc {
        id: "quick-filter-pills",
        title: "QuickFilterPills",
        category: "navigation",
        summary: "快捷筛选胶囊：受控 items/active + onchange，支持 disabled。",
        props: &["items: Vec<String>", "active", "onchange", "disabled", "component_id"],
        snippet: "items, active, onchange",
    },
    PrimitiveDoc {
        id: "split-pane",
        title: "SplitPane",
        category: "navigation",
        summary: "分栏容器：left/right 插槽，支持 title/orientation，可选 component_id。",
        props: &["left", "right", "title", "orientation", "component_id"],
        snippet: "left, right, title: None, orientation: None",
    },
    PrimitiveDoc {
        id: "floating-action-button",
        title: "FloatingActionButton",
        category: "navigation",
        summary: "悬浮操作按钮：label/icon + onclick，支持 disabled。",
        props: &["label", "icon", "onclick", "disabled", "component_id"],
        snippet: "label: \"新建\".to_string(), icon: Some(\"add\".to_string()), onclick",
    },
    PrimitiveDoc {
        id: "floating-toolbar",
        title: "FloatingToolbar",
        category: "navigation",
        summary: "悬浮工具条：items + onchoose，支持 disabled。",
        props: &["items: Vec<String>", "title", "onchoose", "disabled", "component_id"],
        snippet: "items, title: None, onchoose",
    },
    PrimitiveDoc {
        id: "split-button",
        title: "SplitButton",
        category: "navigation",
        summary: "分裂按钮：主操作 + 菜单项，受控 open，支持 disabled。",
        props: &["label", "menu_items: Vec<String>", "open: bool", "onclick", "ontoggle", "onchoose", "disabled", "component_id"],
        snippet: "label: \"发布\".to_string(), menu_items, open, onclick, ontoggle, onchoose",
    },
    PrimitiveDoc {
        id: "shortcut-bar",
        title: "ShortcutBar",
        category: "navigation",
        summary: "快捷键栏：items(key,label) 展示，可选 aria_label/component_id。",
        props: &["items: Vec<(String, String)>", "aria_label", "component_id"],
        snippet: "items: vec![(\"⌘K\".to_string(), \"搜索\".to_string())]",
    },
    PrimitiveDoc {
        id: "copy-button",
        title: "CopyButton",
        category: "navigation",
        summary: "复制按钮：label/copied 状态 + onclick，支持 disabled。",
        props: &["label", "copied: bool", "copied_label", "onclick", "disabled", "component_id"],
        snippet: "label: \"复制\".to_string(), copied: false, onclick",
    },
    PrimitiveDoc {
        id: "steps",
        title: "Steps",
        category: "navigation",
        summary: "步骤条；items + current，可选 component_id。",
        props: &["items: Vec<String>", "current: usize", "aria_label", "component_id"],
        snippet: "items: vec![\"开始\".to_string(), \"完成\".to_string()], current: 0",
    },
    PrimitiveDoc {
        id: "timeline",
        title: "Timeline",
        category: "data",
        summary: "时间线；items.",
        props: &["items: Vec<String>"],
        snippet: "items: vec![\"创建\".to_string(), \"发布\".to_string()]",
    },
    PrimitiveDoc {
        id: "descriptions",
        title: "Descriptions",
        category: "data",
        summary: "描述列表：items(key,value) 展示，可选 title/component_id。",
        props: &["items: Vec<(String, String)>", "title", "component_id"],
        snippet: "items: vec![(\"名称\".to_string(), \"one\".to_string())]",
    },
    PrimitiveDoc {
        id: "key-value",
        title: "KeyValue",
        category: "data",
        summary: "键值对列表：items(key,value)，可选 title/component_id。",
        props: &["items: Vec<(String, String)>", "title", "component_id"],
        snippet: "items: vec![(\"版本\".to_string(), \"1.0\".to_string())]",
    },
    PrimitiveDoc {
        id: "stat-card",
        title: "StatCard",
        category: "data",
        summary: "统计卡片：label/value + note/trend，可选 component_id。",
        props: &["label", "value", "note", "trend", "component_id"],
        snippet: "label: \"请求\".to_string(), value: \"128\".to_string(), note: None, trend: None",
    },
    PrimitiveDoc {
        id: "statistic-trend",
        title: "StatisticTrend",
        category: "data",
        summary: "趋势统计：label/value/delta + direction/note，可选 component_id。",
        props: &["label", "value", "delta", "direction", "note", "component_id"],
        snippet: "label: \"转化率\".to_string(), value: \"12%\".to_string(), delta: \"+2%\".to_string(), direction: Some(\"up\".to_string())",
    },
    PrimitiveDoc {
        id: "sparkline",
        title: "Sparkline",
        category: "data",
        summary: "迷你折线图：values + width/height/aria_label，可选 component_id。",
        props: &["values: Vec<f32>", "width", "height", "aria_label", "component_id"],
        snippet: "values: vec![1.0, 3.0, 2.0, 5.0]",
    },
    PrimitiveDoc {
        id: "list",
        title: "List",
        category: "data",
        summary: "列表：items + title/ordered，可选 component_id。",
        props: &["items: Vec<String>", "title", "ordered", "component_id"],
        snippet: "items: vec![\"项目 A\".to_string()], title: None, ordered: Some(false)",
    },
    PrimitiveDoc {
        id: "heatmap",
        title: "Heatmap",
        category: "data",
        summary: "热力图：values + columns/max/label，可选 component_id。",
        props: &["values: Vec<u32>", "columns", "max", "label", "component_id"],
        snippet: "values: vec![0, 1, 2, 3], columns: Some(4), max: Some(3)",
    },
    PrimitiveDoc {
        id: "tree-view",
        title: "TreeView",
        category: "data",
        summary: "树视图：受控 items(TreeNode)/active + onchange，支持 disabled。",
        props: &["items: Vec<TreeNode>", "active", "onchange", "aria_label", "disabled", "component_id"],
        snippet: "items, active: None, onchange",
    },
    PrimitiveDoc {
        id: "kanban",
        title: "Kanban",
        category: "data",
        summary: "看板：columns(name,items) + title，可选 component_id。",
        props: &["columns: Vec<(String, Vec<String>)>", "title", "component_id"],
        snippet: "columns: vec![(\"Todo\".to_string(), vec![\"任务\".to_string()])], title: None",
    },
    PrimitiveDoc {
        id: "masonry",
        title: "Masonry",
        category: "data",
        summary: "瀑布流：items + columns，可选 component_id。",
        props: &["items: Vec<String>", "columns", "component_id"],
        snippet: "items: vec![\"卡片\".to_string()], columns: Some(3)",
    },
    PrimitiveDoc {
        id: "markdown-preview",
        title: "MarkdownPreview",
        category: "data",
        summary: "Markdown 预览：value + title，可选 component_id。",
        props: &["value", "title", "component_id"],
        snippet: "value: \"# Hello\".to_string(), title: None",
    },
    PrimitiveDoc {
        id: "json-viewer",
        title: "JsonViewer",
        category: "data",
        summary: "JSON 查看器：value + title/max_height，可选 component_id。",
        props: &["value", "title", "max_height", "component_id"],
        snippet: "value: \"{\\\"ok\\\":true}\".to_string(), title: None, max_height: None",
    },
    PrimitiveDoc {
        id: "diff-viewer",
        title: "DiffViewer",
        category: "data",
        summary: "Diff 查看：old/new + filename，可选 component_id。",
        props: &["old", "new", "filename", "component_id"],
        snippet: "old: \"a\".to_string(), new: \"b\".to_string(), filename: None",
    },
    PrimitiveDoc {
        id: "terminal",
        title: "Terminal",
        category: "data",
        summary: "终端输出：lines + title，可选 component_id。",
        props: &["lines: Vec<String>", "title", "component_id"],
        snippet: "lines: vec![\"$ echo hi\".to_string()], title: None",
    },
    PrimitiveDoc {
        id: "log-stream",
        title: "LogStream",
        category: "data",
        summary: "日志流：lines + title，可选 component_id。",
        props: &["lines: Vec<String>", "title", "component_id"],
        snippet: "lines: vec![\"INFO started\".to_string()], title: None",
    },
    PrimitiveDoc {
        id: "chat-bubble",
        title: "ChatBubble",
        category: "data",
        summary: "聊天气泡：message + role/author，可选 component_id。",
        props: &["message", "role", "author", "component_id"],
        snippet: "message: \"你好\".to_string(), role: Some(\"user\".to_string()), author: None",
    },
    PrimitiveDoc {
        id: "sync-status",
        title: "SyncStatus",
        category: "data",
        summary: "同步状态：label/status/detail，可选 component_id。",
        props: &["label", "status", "detail", "component_id"],
        snippet: "label: \"同步\".to_string(), status: Some(\"ok\".to_string()), detail: None",
    },
    PrimitiveDoc {
        id: "release-notes",
        title: "ReleaseNotes",
        category: "data",
        summary: "发布说明：version/title/items，可选 component_id。",
        props: &["version", "title", "items: Vec<String>", "component_id"],
        snippet: "version: \"v1.0\".to_string(), title: \"更新\".to_string(), items: vec![]",
    },
    PrimitiveDoc {
        id: "metric-ring",
        title: "MetricRing",
        category: "data",
        summary: "环形指标：value/max/label，可选 component_id。",
        props: &["value: u32", "max", "label", "component_id"],
        snippet: "value: 72, max: Some(100), label: \"完成率\".to_string()",
    },
    PrimitiveDoc {
        id: "segmented-control",
        title: "SegmentedControl",
        category: "data",
        summary: "分段控制：受控 items/active + onchange，支持 disabled。",
        props: &["items: Vec<String>", "active", "onchange", "aria_label", "disabled", "component_id"],
        snippet: "items: vec![\"日\".to_string(), \"周\".to_string()], active, onchange",
    },
    PrimitiveDoc {
        id: "popover",
        title: "Popover",
        category: "overlays",
        summary: "弹出层；open + ontoggle + children，支持 disabled。",
        props: &["label", "open", "ontoggle", "children", "disabled", "component_id"],
        snippet: "label: \"更多\".to_string(), open, ontoggle, children",
    },
    PrimitiveDoc {
        id: "combobox",
        title: "Combobox",
        category: "forms",
        summary: "可搜索选择；query/options + onquery/onselect.",
        props: &["label", "query", "options", "onquery", "onselect"],
        snippet: "label: \"服务\".to_string(), query, options: vec![], onquery, onselect",
    },
    PrimitiveDoc {
        id: "field",
        title: "Field",
        category: "forms",
        summary: "兼容字段包装（label + input）；新代码优先 Input。",
        props: &["label: String", "value: String", "placeholder: String", "oninput", "input_type", "autocomplete"],
        snippet: "label: \"名称\".to_string(), value, placeholder: \"请输入\".to_string(), oninput",
    },
    PrimitiveDoc {
        id: "notice",
        title: "Notice",
        category: "feedback",
        summary: "轻量通知条（message/detail/is_error）。",
        props: &["message: String", "detail: String", "is_error: bool"],
        snippet: "message: \"提示\".to_string(), detail: String::new(), is_error: false",
    },
    PrimitiveDoc {
        id: "spinner",
        title: "Spinner",
        category: "feedback",
        summary: "加载指示器；role=status + aria-live=polite。",
        props: &["label: String"],
        snippet: "label: \"加载中\".to_string()",
    },
    PrimitiveDoc {
        id: "status-badge",
        title: "StatusBadge",
        category: "basic",
        summary: "服务状态徽标（healthy/degraded/down/unknown）。",
        props: &["status: ServiceStatus"],
        snippet: "status: ServiceStatus::Healthy",
    },
    PrimitiveDoc {
        id: "ticket-status-badge",
        title: "TicketStatusBadge",
        category: "basic",
        summary: "工单状态徽标（open/in_progress/resolved/closed）。",
        props: &["status: TicketStatus"],
        snippet: "status: TicketStatus::Open",
    },
    PrimitiveDoc {
        id: "role-badge",
        title: "RoleBadge",
        category: "basic",
        summary: "角色徽标（viewer/operator/admin）。",
        props: &["role: Role"],
        snippet: "role: Role::Admin",
    },
    PrimitiveDoc {
        id: "brand-mark",
        title: "BrandMark",
        category: "layout",
        summary: "品牌字标与可选徽章槽位。",
        props: &["brand: String", "children: Element"],
        snippet: "brand: \"one\".to_string()",
    },
    PrimitiveDoc {
        id: "dropdown-menu",
        title: "DropdownMenu",
        category: "overlays",
        summary: "下拉菜单（items + open/ontoggle/onchoose），支持键盘选择与 disabled。",
        props: &["label: String", "items: Vec<String>", "open: bool", "ontoggle", "onchoose", "disabled", "component_id"],
        snippet: "label: \"更多\".to_string(), items: vec![\"编辑\".to_string()], open, ontoggle, onchoose",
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
        // 核心目录可扩展，但必须覆盖 Stitch 主目录中的核心原语且无重复。
        assert!(PRIMITIVE_DOCS.len() >= 31);
        let mut ids = PRIMITIVE_DOCS.iter().map(|doc| doc.id).collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), PRIMITIVE_DOCS.len());
        for required in [
            "button",
            "input",
            "select",
            "table",
            "modal",
            "toast",
            "tabs",
            "pagination",
            "navbar",
            "sidebar",
            "progress",
        ] {
            assert!(ids.binary_search(&required).is_ok(), "missing {required}");
        }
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
