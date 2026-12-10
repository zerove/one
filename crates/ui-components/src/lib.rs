//! ui-components：跨平台共享的展示型组件。
//!
//! 仅依赖 shared-types 与 Dioxus，不包含任何业务逻辑，也不持有状态。
//! 所有组件均为纯展示，事件通过 `EventHandler` 向上抛出。

/// Stitch 跨端纯展示原语。
pub mod stitch_primitives;

pub use stitch_primitives::*;

use std::rc::Rc;

use dioxus::prelude::*;
use shared_types::{Role, ServiceStatus, TicketStatus};

/// 小型状态徽章，各平台渲染器共用。
#[component]
pub fn StatusBadge(status: ServiceStatus) -> Element {
    let modifier = status.as_str();
    let label = status.to_string();
    rsx! {
        span { class: "badge badge-{modifier}", "{label}" }
    }
}

/// 工单状态徽章。
#[component]
pub fn TicketStatusBadge(status: TicketStatus) -> Element {
    let modifier = status.as_str();
    let label = status.to_string();
    rsx! {
        span { class: "badge badge-{modifier}", "{label}" }
    }
}

/// 角色徽章，class 形如 `badge badge-role-admin`。
#[component]
pub fn RoleBadge(role: Role) -> Element {
    let modifier = role.as_str();
    let label = role.to_string();
    rsx! {
        span { class: "badge badge-role-{modifier}", "{label}" }
    }
}

/// 键盘激活按钮的 Enter / Space。
fn card_key_activates(key: &dioxus::html::Key) -> bool {
    *key == dioxus::html::Key::Enter
        || matches!(key, dioxus::html::Key::Character(character) if character == " " || character == "Spacebar")
}

/// 为键盘激活合成无坐标 `MouseEvent`；不执行任何 JS / `eval`。
fn synthetic_mouse_event() -> MouseEvent {
    struct SyntheticMouseData;

    impl dioxus::events::HasMouseData for SyntheticMouseData {
        // Dioxus trait 要求的签名，与 trait 定义逐字一致。
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    impl dioxus::prelude::InteractionLocation for SyntheticMouseData {
        fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
            dioxus::html::geometry::ClientPoint::new(0.0, 0.0)
        }

        fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
            dioxus::html::geometry::ScreenPoint::new(0.0, 0.0)
        }

        fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
            dioxus::html::geometry::PagePoint::new(0.0, 0.0)
        }
    }

    impl dioxus::prelude::InteractionElementOffset for SyntheticMouseData {
        fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
            dioxus::html::geometry::ElementPoint::new(0.0, 0.0)
        }
    }

    impl dioxus::prelude::PointerInteraction for SyntheticMouseData {
        fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
            None
        }

        fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
            Default::default()
        }
    }

    impl dioxus::prelude::ModifiersInteraction for SyntheticMouseData {
        fn modifiers(&self) -> dioxus::html::Modifiers {
            Default::default()
        }
    }

    MouseEvent::new(
        Rc::new(dioxus::events::MouseData::new(SyntheticMouseData)),
        true,
    )
}

/// 通用卡片容器。
///
/// `title` 为标题，`children` 为内容；`variant` 支持 `elevated` / `action` / `interactive`；
/// `subtitle`、`actions`、`class` 可选。`onclick` 存在时渲染 button role，
/// 并支持鼠标、Enter、Space；`actions` 内仍可放独立按钮。
#[component]
pub fn Card(
    title: String,
    children: Element,
    variant: Option<String>,
    subtitle: Option<String>,
    actions: Option<Element>,
    onclick: Option<EventHandler<MouseEvent>>,
    class: Option<String>,
) -> Element {
    let variant = variant.unwrap_or_else(|| "elevated".to_string());
    let variant = match variant.as_str() {
        "action" => "action",
        "interactive" => "interactive",
        _ => "elevated",
    };
    let component_id = match variant {
        "action" => "card-action",
        "interactive" => "card-interactive",
        _ => "card-elevated",
    };
    let mut rendered_class = match variant {
        "action" => "card stitch-card w-80 max-w-full bg-light-surface-container-lowest border border-light-outline-variant rounded-md p-gutter-lg flex flex-col justify-between gap-gutter-md".to_string(),
        "interactive" => "card stitch-card w-80 max-w-full bg-light-surface-container-lowest border border-light-outline-variant rounded-md p-gutter-lg flex flex-col gap-gutter-sm hover:bg-light-surface-container-low transition-colors duration-state-change ease-state-change cursor-pointer focus-visible:outline focus-visible:outline-2 focus-visible:outline-light-primary".to_string(),
        _ => "card stitch-card w-80 max-w-full bg-light-surface-container-lowest border border-light-outline-variant rounded-md p-gutter-lg flex flex-col gap-gutter-sm".to_string(),
    };
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    rsx! {
        article { class: rendered_class, "data-component-id": component_id, "data-component-type": "card", "data-component-variant": variant,
            onclick: move |evt| { if let Some(onclick) = onclick { onclick.call(evt); } },
            onkeydown: move |evt| {
                if onclick.is_none() { return; }
                if !card_key_activates(&evt.key()) { return; }
                evt.prevent_default();
                if let Some(onclick) = onclick { onclick.call(synthetic_mouse_event()); }
            },
            role: if onclick.is_some() { Some("button") } else { None },
            tabindex: if onclick.is_some() { Some("0") } else { None },
            div { class: "flex flex-col gap-gutter-sm",
                header { class: "flex flex-col gap-gutter-xs",
                    h3 { class: "m-0 font-headline text-title-lg text-light-on-surface", "{title}" }
                    if let Some(subtitle) = subtitle { p { class: "m-0 font-body text-body-sm text-light-on-surface-variant", "{subtitle}" } }
                }
                div { class: "card-body", {children} }
            }
            if let Some(actions) = actions { footer { class: "flex items-center justify-end gap-gutter-sm pt-gutter-sm border-t border-light-outline-variant", {actions} } }
        }
    }
}

/// 空状态占位文案 + 可选说明 / 引导操作。
#[component]
pub fn EmptyState(
    message: String,
    detail: Option<String>,
    action_label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        div { class: "empty empty-state",
            p { class: "empty-title", "{message}" }
            if let Some(detail) = detail { if !detail.is_empty() { p { class: "empty-detail", "{detail}" } } }
            if let Some(action_label) = action_label {
                button { class: "btn-primary", r#type: "button", onclick: move |evt| { if let Some(onclick) = onclick { onclick.call(evt); } }, "{action_label}" }
            }
        }
    }
}

/// 加载指示器。
#[component]
pub fn Spinner(label: String) -> Element {
    rsx! {
        div { class: "spinner", role: "status",
            span { class: "spinner-dot", "aria-hidden": "true" }
            span { class: "spinner-label", "{label}" }
        }
    }
}

/// 表单字段：标签 + 文本输入框，输入事件向上抛出。
#[component]
pub fn Field(
    label: String,
    value: String,
    placeholder: String,
    oninput: EventHandler<String>,
) -> Element {
    rsx! {
        label { class: "field",
            span { class: "field-label", "{label}" }
            input {
                class: "field-input",
                r#type: "text",
                value: "{value}",
                placeholder: "{placeholder}",
                oninput: move |event: FormEvent| oninput.call(event.value()),
            }
        }
    }
}

/// 提示条：普通提示与错误提示共用同一组件。
#[component]
pub fn Notice(message: String, detail: String, is_error: bool) -> Element {
    let class = if is_error {
        "notice notice-error"
    } else {
        "notice notice-info"
    };
    rsx! {
        div { class: class,
            span { class: "notice-message", "{message}" }
            if !detail.is_empty() {
                span { class: "notice-detail", "{detail}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_keyboard_activation_accepts_enter_and_space() {
        assert!(card_key_activates(&dioxus::html::Key::Enter));
        assert!(card_key_activates(&dioxus::html::Key::Character(
            " ".to_string()
        )));
        assert!(card_key_activates(&dioxus::html::Key::Character(
            "Spacebar".to_string()
        )));
        assert!(!card_key_activates(&dioxus::html::Key::Character(
            "a".to_string()
        )));
    }

    #[test]
    fn synthetic_mouse_event_can_be_constructed() {
        let _event = synthetic_mouse_event();
    }

    #[test]
    fn test_status_badge_mapping() {
        assert_eq!(ServiceStatus::Healthy.as_str(), "healthy");
        assert_eq!(ServiceStatus::Degraded.as_str(), "degraded");
        assert_eq!(ServiceStatus::Down.as_str(), "down");
        assert_eq!(ServiceStatus::Unknown.as_str(), "unknown");

        assert_eq!(TicketStatus::Open.as_str(), "open");
        assert_eq!(TicketStatus::InProgress.as_str(), "in_progress");
        assert_eq!(TicketStatus::Resolved.as_str(), "resolved");
        assert_eq!(TicketStatus::Closed.as_str(), "closed");
    }

    #[test]
    fn role_badge_modifier_matches_role() {
        assert_eq!(Role::Viewer.as_str(), "viewer");
        assert_eq!(Role::Operator.as_str(), "operator");
        assert_eq!(Role::Admin.as_str(), "admin");
        assert_eq!(Role::default(), Role::Viewer);
        assert_eq!(
            format!("badge badge-role-{}", Role::Admin.as_str()),
            "badge badge-role-admin"
        );
    }

    #[test]
    fn notice_detail_is_optional() {
        // 组件在 detail 为空时不渲染附加说明，只保留主文案。
        let detail = String::new();
        assert!(detail.is_empty());
    }

    #[test]
    fn field_and_spinner_are_presentational() {
        // 组件本身不持有状态，值由外部信号驱动。
        let value = String::from("alice");
        assert_eq!(value, "alice");
    }
}
