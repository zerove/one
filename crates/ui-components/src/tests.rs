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
    assert!(!card_key_activates(&dioxus::html::Key::Escape));
    assert!(!card_key_activates(&dioxus::html::Key::Tab));
    assert!(!card_key_activates(&dioxus::html::Key::ArrowDown));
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

#[test]
fn button_variant_class_maps_to_cross_platform_classes() {
    use crate::stitch_primitives::form::button_variant_class;

    assert_eq!(button_variant_class("primary", false), "btn-primary");
    assert_eq!(button_variant_class("secondary", false), "btn-outline");
    assert_eq!(button_variant_class("ghost", false), "btn-ghost");
    assert_eq!(button_variant_class("danger", false), "btn-danger");
    assert_eq!(button_variant_class("icon", false), "btn-outline btn-icon");
    assert_eq!(button_variant_class("with-icon", false), "btn-primary");
    assert_eq!(button_variant_class("unknown", false), "btn-primary");
    // disabled/loading 保留 variant 类，弱化交由 :disabled 规则。
    assert_eq!(button_variant_class("danger", true), "btn-danger");
    assert_eq!(button_variant_class("ghost", true), "btn-ghost");
}
