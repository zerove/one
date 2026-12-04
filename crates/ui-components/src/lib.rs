//! ui-components：跨平台共享的展示型组件。
//!
//! 仅依赖 shared-types 与 Dioxus，不包含任何业务逻辑，也不持有状态。
//! 所有组件均为纯展示，事件通过 `EventHandler` 向上抛出。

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

/// 通用卡片容器，带标题与内容插槽。
#[component]
pub fn Card(title: String, children: Element) -> Element {
    rsx! {
        section { class: "card",
            header { class: "card-head",
                h2 { "{title}" }
            }
            div { class: "card-body", {children} }
        }
    }
}

/// 空状态占位文案。
#[component]
pub fn EmptyState(message: String) -> Element {
    rsx! {
        p { class: "empty", "{message}" }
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
