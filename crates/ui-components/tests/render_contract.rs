//! 组件渲染契约测试：验证契约要求的 class 与结构确实出现在渲染输出中。
//!
//! 通过 `dioxus_core::WriteMutations` 收集 `class` 属性（模板静态属性 +
//! 动态 `set_attribute`），不依赖任何 SSR 渲染器。

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::prelude::*;
use shared_types::{Role, ServiceStatus, TicketStatus};
use ui_components::{
    BrandMark, Card, EmptyState, Field, Notice, PasswordStrength, QrCode, RoleBadge, Spinner,
    StatusBadge, TicketStatusBadge,
};

#[derive(Default)]
struct Collector {
    classes: Vec<String>,
    listeners: Vec<String>,
    attributes: Vec<(String, String)>,
}

fn walk_nodes(nodes: &[TemplateNode], out: &mut Collector) {
    for node in nodes {
        if let TemplateNode::Element {
            attrs, children, ..
        } = node
        {
            for attr in attrs.iter() {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    if *name == "class" {
                        out.classes.push(value.to_string());
                    }
                    out.attributes
                        .push(((*name).to_string(), (*value).to_string()));
                }
            }
            walk_nodes(children, out);
        }
    }
}

impl WriteMutations for Collector {
    fn append_children(&mut self, _id: ElementId, _m: usize) {}
    fn assign_node_id(&mut self, _path: &'static [u8], _id: ElementId) {}
    fn create_placeholder(&mut self, _id: ElementId) {}
    fn create_text_node(&mut self, _value: &str, _id: ElementId) {}
    fn load_template(&mut self, template: Template, index: usize, _id: ElementId) {
        walk_nodes(&template.roots[index..index + 1], self);
    }
    fn replace_node_with(&mut self, _id: ElementId, _m: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _path: &'static [u8], _m: usize) {}
    fn insert_nodes_after(&mut self, _id: ElementId, _m: usize) {}
    fn insert_nodes_before(&mut self, _id: ElementId, _m: usize) {}
    fn set_attribute(
        &mut self,
        name: &'static str,
        _ns: Option<&'static str>,
        value: &AttributeValue,
        _id: ElementId,
    ) {
        if let AttributeValue::Text(text) = value {
            if name == "class" {
                self.classes.push(text.to_string());
            }
            self.attributes.push((name.to_string(), text.to_string()));
        }
    }
    fn set_node_text(&mut self, _value: &str, _id: ElementId) {}
    fn create_event_listener(&mut self, name: &'static str, _id: ElementId) {
        self.listeners.push(name.to_string());
    }
    fn remove_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
    fn remove_node(&mut self, _id: ElementId) {}
    fn push_root(&mut self, _id: ElementId) {}
}

fn rendered_listeners(app: fn() -> Element) -> Vec<String> {
    let mut dom = VirtualDom::new(app);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    collector.listeners
}

fn rendered_classes(app: fn() -> Element) -> Vec<String> {
    let mut dom = VirtualDom::new(app);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    collector.classes
}

fn rendered_attributes(app: fn() -> Element) -> Vec<(String, String)> {
    let mut dom = VirtualDom::new(app);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    collector.attributes
}

fn format_attrs(attrs: &[(String, String)]) -> String {
    attrs
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn has_class(rendered: &[String], name: &str) -> bool {
    rendered
        .iter()
        .flat_map(|value| value.split_whitespace())
        .any(|token| token == name)
}

// ---- 各契约组件的渲染外壳 -------------------------------------------------

fn render_card() -> Element {
    rsx! { Card { title: "标题".to_string(), p { "内容" } } }
}
fn render_empty() -> Element {
    rsx! { EmptyState { message: "暂无数据".to_string() } }
}
fn render_spinner() -> Element {
    rsx! { Spinner { label: "加载中".to_string() } }
}
fn render_role_badge() -> Element {
    rsx! { RoleBadge { role: Role::Admin } }
}
fn render_status_badge() -> Element {
    rsx! { StatusBadge { status: ServiceStatus::Healthy } }
}
fn render_ticket_status_badge() -> Element {
    rsx! { TicketStatusBadge { status: TicketStatus::Open } }
}
fn render_field() -> Element {
    rsx! { Field { label: "名称".to_string(), value: "a".to_string(), placeholder: "请输入".to_string(), oninput: move |_| {} } }
}
fn render_password_field() -> Element {
    rsx! { Field { label: "密码".to_string(), value: "secret".to_string(), placeholder: "请输入密码".to_string(), oninput: move |_| {}, input_type: Some("password".to_string()), autocomplete: Some("current-password".to_string()) } }
}
fn render_notice_error() -> Element {
    rsx! { Notice { message: "出错".to_string(), detail: "详情".to_string(), is_error: true } }
}
fn render_notice_info() -> Element {
    rsx! { Notice { message: "提示".to_string(), detail: String::new(), is_error: false } }
}
fn render_brand_mark() -> Element {
    rsx! { BrandMark { brand: "one".to_string(), children: rsx! { span { class: "badge", "v1" } } } }
}
fn render_brand_mark_no_badge() -> Element {
    rsx! { BrandMark { brand: "one".to_string(), children: rsx! {} } }
}

// ---- 契约断言 ---------------------------------------------------------------

#[test]
fn contract_component_class_names() {
    let card = rendered_classes(render_card);
    assert!(has_class(&card, "card"), "Card 缺少 class `card`");
    assert!(has_class(&card, "card-body"), "Card 缺少 `card-body`");

    let empty = rendered_classes(render_empty);
    assert!(has_class(&empty, "empty"), "EmptyState 缺少 `empty`");

    let spinner = rendered_classes(render_spinner);
    assert!(has_class(&spinner, "spinner"), "Spinner 缺少 `spinner`");
    assert!(
        has_class(&spinner, "spinner-label"),
        "Spinner 缺少 `spinner-label`"
    );

    let role = rendered_classes(render_role_badge);
    assert!(has_class(&role, "badge"), "RoleBadge 缺少 `badge`");
    assert!(
        has_class(&role, "badge-role-admin"),
        "RoleBadge 缺少 `badge-role-admin`"
    );

    // 既有组件不被改动。
    let status = rendered_classes(render_status_badge);
    assert!(has_class(&status, "badge-healthy"), "StatusBadge");
    let ticket = rendered_classes(render_ticket_status_badge);
    assert!(has_class(&ticket, "badge-open"), "TicketStatusBadge");
}

#[test]
fn brand_mark_renders_wordmark_and_optional_badge() {
    let with_badge = rendered_classes(render_brand_mark);
    assert!(
        has_class(&with_badge, "wb-brand"),
        "BrandMark 缺少 `wb-brand`"
    );
    assert!(
        has_class(&with_badge, "wb-logo"),
        "BrandMark 缺少 `wb-logo`"
    );
    assert!(has_class(&with_badge, "badge"), "BrandMark 尾随徽章未渲染");
    let without = rendered_classes(render_brand_mark_no_badge);
    assert!(
        has_class(&without, "wb-brand"),
        "无徽章 BrandMark 缺少 `wb-brand`"
    );
    assert!(
        !has_class(&without, "badge"),
        "无徽章 BrandMark 不应渲染徽章"
    );
}

#[test]
fn field_renders_label_input_and_placeholder_wiring() {
    let field = rendered_classes(render_field);
    assert!(has_class(&field, "field"), "Field 缺少 `field`");
    assert!(has_class(&field, "field-label"), "Field 缺少 `field-label`");
    assert!(has_class(&field, "field-input"), "Field 缺少 `field-input`");
    let attrs = rendered_attributes(render_field);
    assert!(
        attrs
            .iter()
            .any(|(name, value)| name == "type" && value == "text"),
        "缺省输入类型应为 text: {}",
        format_attrs(&attrs)
    );
    let password_attrs = rendered_attributes(render_password_field);
    assert!(
        password_attrs
            .iter()
            .any(|(name, value)| name == "type" && value == "password"),
        "密码字段必须渲染 type=password: {}",
        format_attrs(&password_attrs)
    );
    assert!(
        password_attrs
            .iter()
            .any(|(name, value)| name == "autocomplete" && value == "current-password"),
        "密码字段应带 autocomplete=current-password: {}",
        format_attrs(&password_attrs)
    );
}

#[test]
fn notice_kind_and_detail_rendering() {
    let error = rendered_classes(render_notice_error);
    assert!(has_class(&error, "notice"), "Notice 缺少 `notice`");
    assert!(has_class(&error, "notice-error"), "Notice error kind");
    assert!(has_class(&error, "notice-message"), "Notice message");
    assert!(has_class(&error, "notice-detail"), "Notice detail");

    let info = rendered_classes(render_notice_info);
    assert!(has_class(&info, "notice-info"), "Notice info kind");
    // detail 为空时不渲染附加说明。
    assert!(
        !has_class(&info, "notice-detail"),
        "Notice 空 detail 不应渲染"
    );
}

fn render_password_strength_unicode() -> Element {
    rsx! { PasswordStrength { value: "密码密码".to_string(), min_length: Some(4) } }
}

#[test]
fn password_strength_length_checklist_counts_unicode_characters() {
    let rendered = rendered_classes(render_password_strength_unicode);
    let done_count = rendered
        .iter()
        .filter(|value| value.as_str() == "done")
        .count();
    // 长度达标 + “符号”（非 ASCII 字母数字）两项为 done；大小写与数字不满足。
    assert_eq!(done_count, 2, "PasswordStrength");
}

fn render_interactive_card() -> Element {
    rsx! { Card { title: "交互".to_string(), onclick: EventHandler::new(|_| {}), p { "内容" } } }
}

#[test]
fn interactive_card_renders_mouse_and_keyboard_activation() {
    let listeners = rendered_listeners(render_interactive_card);
    assert!(
        listeners.iter().filter(|name| *name == "click").count() == 1,
        "listeners={}",
        listeners.join(", ")
    );
    assert!(
        listeners.iter().filter(|name| *name == "keydown").count() == 1,
        "listeners={}",
        listeners.join(", ")
    );
}

fn render_qrcode() -> Element {
    rsx! { QrCode { value: "https://example.com".to_string(), size: Some(160) } }
}

#[test]
fn qrcode_renders_generated_svg_not_fallback() {
    let rendered = rendered_classes(render_qrcode);
    assert!(
        rendered
            .iter()
            .filter(|value| value.contains("stitch-qr-code"))
            .count()
            == 1,
        "QrCode root: {}",
        rendered.join(" | ")
    );
    assert!(
        rendered
            .iter()
            .filter(|value| value.contains("qr-code-svg"))
            .count()
            == 1,
        "QrCode SVG output / no fallback: {}",
        rendered.join(" | ")
    );
}

fn render_interactive_card_with_actions() -> Element {
    rsx! {
        Card {
            title: "交互".to_string(),
            onclick: EventHandler::new(|_| {}),
            actions: Some(rsx! { button { "动作" } }),
            p { "内容" }
        }
    }
}

#[test]
fn interactive_card_with_actions_renders_boundary_handlers() {
    let listeners = rendered_listeners(render_interactive_card_with_actions);
    // article + actions footer both have click/keydown to keep card activation and action boundary explicit.
    assert_eq!(
        listeners.iter().filter(|name| *name == "click").count(),
        2,
        "listeners={}",
        listeners.join(", ")
    );
    assert_eq!(
        listeners.iter().filter(|name| *name == "keydown").count(),
        2,
        "listeners={}",
        listeners.join(", ")
    );
}

fn render_select_error() -> Element {
    rsx! {
        ui_components::Select {
            label: "平台".to_string(),
            value: "web".to_string(),
            options: vec!["web".to_string()],
            onchange: move |_| {},
            error: Some("请选择".to_string()),
        }
    }
}

#[test]
fn select_error_renders_alert_role_and_invalid_state() {
    let mut dom = VirtualDom::new(render_select_error);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    assert!(
        collector
            .attributes
            .iter()
            .any(|(k, v)| k == "role" && v == "alert"),
        "Select error 应使用 role=alert"
    );
    assert!(
        collector
            .attributes
            .iter()
            .any(|(k, v)| k == "aria-invalid" && v == "true"),
        "Select error 应设置 aria-invalid=true"
    );
}

#[test]
fn checkbox_radio_toggle_auto_generate_linked_id() {
    fn render_checkbox() -> Element {
        rsx! { ui_components::Checkbox { label: "C".to_string(), checked: false, onchange: |_| {} } }
    }
    fn render_radio() -> Element {
        rsx! {
            ui_components::Radio {
                label: "R".to_string(),
                checked: false,
                name: "g".to_string(),
                onchange: |_| {}
            }
        }
    }
    fn render_toggle() -> Element {
        rsx! { ui_components::Toggle { label: "T".to_string(), checked: false, onchange: |_| {} } }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    for (name, app, prefix) in [
        (
            "checkbox",
            render_checkbox as fn() -> Element,
            "checkbox-auto-",
        ),
        ("radio", render_radio as fn() -> Element, "radio-auto-"),
        ("toggle", render_toggle as fn() -> Element, "toggle-auto-"),
    ] {
        let attrs = rendered_attributes(app);
        let id = attr_value(&attrs, "id").unwrap_or("");
        assert!(!id.is_empty(), "{name} 应生成 id 属性");
        assert!(id.starts_with(prefix), "{name} id={id}");
    }
}

#[test]
fn slider_textarea_auto_generate_linked_id() {
    fn render_slider() -> Element {
        rsx! {
            ui_components::Slider {
                label: "S".to_string(),
                value: "1".to_string(),
                oninput: |_| {}
            }
        }
    }
    fn render_textarea() -> Element {
        rsx! {
            ui_components::Textarea {
                label: "T".to_string(),
                value: String::new(),
                placeholder: "p".to_string(),
                oninput: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    for (name, app, prefix) in [
        ("slider", render_slider as fn() -> Element, "slider-auto-"),
        (
            "textarea",
            render_textarea as fn() -> Element,
            "textarea-auto-",
        ),
    ] {
        let attrs = rendered_attributes(app);
        let id = attr_value(&attrs, "id").unwrap_or("");
        assert!(!id.is_empty(), "{name} 应生成 id 属性");
        assert!(id.starts_with(prefix), "{name} id={id}");
    }
}

#[test]
fn date_time_picker_auto_generate_linked_id() {
    fn render_date() -> Element {
        rsx! {
            ui_components::DatePicker {
                label: "D".to_string(),
                value: String::new(),
                onchange: |_| {}
            }
        }
    }
    fn render_time() -> Element {
        rsx! {
            ui_components::TimePicker {
                label: "T".to_string(),
                value: String::new(),
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    for (name, app, prefix) in [
        (
            "date-picker",
            render_date as fn() -> Element,
            "date-picker-auto-",
        ),
        (
            "time-picker",
            render_time as fn() -> Element,
            "time-picker-auto-",
        ),
    ] {
        let attrs = rendered_attributes(app);
        let id = attr_value(&attrs, "id").unwrap_or("");
        assert!(!id.is_empty(), "{name} 应生成 id 属性");
        assert!(id.starts_with(prefix), "{name} id={id}");
    }
}

#[test]
fn rich_text_and_prompt_input_auto_generate_id() {
    fn render_rich_text() -> Element {
        rsx! {
            ui_components::RichTextEditor {
                value: String::new(),
                onchange: |_| {}
            }
        }
    }
    fn render_prompt() -> Element {
        rsx! {
            ui_components::PromptInput {
                value: String::new(),
                placeholder: "p".to_string(),
                pending: false,
                oninput: |_| {},
                onsubmit: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    for (name, app, prefix) in [
        (
            "rich-text-editor",
            render_rich_text as fn() -> Element,
            "rich-text-editor-auto-",
        ),
        (
            "prompt-input",
            render_prompt as fn() -> Element,
            "prompt-input-auto-",
        ),
    ] {
        let attrs = rendered_attributes(app);
        let id = attr_value(&attrs, "id").unwrap_or("");
        assert!(!id.is_empty(), "{name} 应生成 id 属性");
        assert!(id.starts_with(prefix), "{name} id={id}");
    }
}

#[test]
fn number_input_auto_generates_id() {
    fn render_number() -> Element {
        rsx! {
            ui_components::NumberInput {
                label: "数量".to_string(),
                value: 1,
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    let attrs = rendered_attributes(render_number);
    let id = attr_value(&attrs, "id").unwrap_or("");
    assert!(!id.is_empty(), "number-input 应生成 id 属性");
    assert!(id.starts_with("number-input-auto-"), "number-input id={id}");
}

#[test]
fn otp_input_has_group_role() {
    fn render_otp() -> Element {
        rsx! {
            ui_components::OtpInput {
                value: "12".to_string(),
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    let attrs = rendered_attributes(render_otp);
    let role = attr_value(&attrs, "role").unwrap_or("");
    assert_eq!(role, "group", "otp-input 应声明 group role");
}

#[test]
fn searchbar_combobox_taginput_auto_generate_id() {
    fn render_searchbar() -> Element {
        rsx! {
            ui_components::SearchBar {
                value: String::new(),
                placeholder: "搜索".to_string(),
                oninput: |_| {}
            }
        }
    }
    fn render_combobox() -> Element {
        rsx! {
            ui_components::Combobox {
                value: String::new(),
                options: vec!["A".to_string()],
                open: false,
                onchange: |_| {},
                ontoggle: |_| {},
                oninput: |_| {}
            }
        }
    }
    fn render_taginput() -> Element {
        rsx! {
            ui_components::TagInput {
                tags: vec![],
                value: String::new(),
                oninput: |_| {},
                onadd: |_| {},
                onremove: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    for (name, app, prefix) in [
        (
            "search-bar",
            render_searchbar as fn() -> Element,
            "search-bar-auto-",
        ),
        (
            "combobox",
            render_combobox as fn() -> Element,
            "combobox-auto-",
        ),
        (
            "tag-input",
            render_taginput as fn() -> Element,
            "tag-input-auto-",
        ),
    ] {
        let attrs = rendered_attributes(app);
        let id = attr_value(&attrs, "id").unwrap_or("");
        assert!(!id.is_empty(), "{name} 应生成 id 属性");
        assert!(id.starts_with(prefix), "{name} id={id}");
    }
}

#[test]
fn cron_picker_auto_generates_linked_id() {
    fn render_cron() -> Element {
        rsx! {
            ui_components::CronPicker {
                value: "0 9 * * *".to_string(),
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    let attrs = rendered_attributes(render_cron);
    let id = attr_value(&attrs, "id").unwrap_or("");
    assert!(!id.is_empty(), "cron-picker 应生成 id 属性");
    assert!(id.starts_with("cron-picker-auto-"), "cron-picker id={id}");
}

#[test]
fn file_upload_auto_generates_id() {
    fn render_upload() -> Element {
        rsx! {
            ui_components::FileUpload {
                label: "F".to_string(),
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    let attrs = rendered_attributes(render_upload);
    let id = attr_value(&attrs, "id").unwrap_or("");
    assert!(!id.is_empty(), "file-upload 应生成 id 属性");
    assert!(id.starts_with("file-upload-auto-"), "file-upload id={id}");
}

#[test]
fn credit_card_input_auto_generates_id() {
    fn render_credit_card() -> Element {
        rsx! {
            ui_components::CreditCardInput {
                label: "Card".to_string(),
                value: String::new(),
                onchange: |_| {}
            }
        }
    }
    fn attr_value<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
        attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    let attrs = rendered_attributes(render_credit_card);
    let id = attr_value(&attrs, "id").unwrap_or("");
    assert!(!id.is_empty(), "credit-card-input 应生成 id 属性");
    assert!(
        id.starts_with("credit-card-input-auto-"),
        "credit-card-input id={id}"
    );
}

#[test]
fn overlay_controls_expose_aria_orientation() {
    fn render_tabs() -> Element {
        rsx! {
            ui_components::Tabs {
                items: vec!["A".to_string(), "B".to_string()],
                active: "A".to_string(),
                onchange: |_| {},
            }
        }
    }
    fn render_dropdown_menu() -> Element {
        rsx! {
            ui_components::DropdownMenu {
                label: "操作".to_string(),
                items: vec!["编辑".to_string()],
                open: true,
                ontoggle: |_| {},
                onchoose: |_| {},
            }
        }
    }
    fn has_attr(attrs: &[(String, String)], name: &str, value: &str) -> bool {
        attrs.iter().any(|(k, v)| k == name && v == value)
    }
    let tabs = rendered_attributes(render_tabs);
    assert!(
        has_attr(&tabs, "aria-orientation", "horizontal"),
        "Tabs tablist 缺少 aria-orientation=horizontal"
    );
    let menu = rendered_attributes(render_dropdown_menu);
    assert!(
        has_attr(&menu, "aria-orientation", "vertical"),
        "DropdownMenu menu 缺少 aria-orientation=vertical"
    );
}
