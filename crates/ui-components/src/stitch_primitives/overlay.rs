//! Stitch 原语 — 浮层与结构件域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::form::next_field_id;
use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;

/// Dropdown 组件。
#[component]
pub fn Dropdown(
    label: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "dropdown".to_string());
    let trigger_id = next_field_id("dropdown-trigger");
    let menu_id = format!("{trigger_id}-menu");
    let variant = if disabled { "disabled" } else { "standard" };
    rsx! {
        div {
            class: "stitch-dropdown",
            "data-component-id": resolved_component_id,
            "data-component-type": "dropdown",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                if evt.key() == dioxus::html::Key::Escape {
                    ontoggle.call(false);
                }
            },
            button {
                class: "stitch-dropdown-trigger",
                id: trigger_id,
                r#type: "button",
                aria_expanded: open.to_string(),
                aria_haspopup: "menu",
                aria_controls: if open && !disabled { Some(menu_id.as_str()) } else { None },
                disabled,
                onclick: move |_| {
                    if disabled {
                        return;
                    }
                    ontoggle.call(!open);
                },
                "{label}"
            }
            if open && !disabled {
                ul { class: "stitch-dropdown-menu", id: menu_id.as_str(), role: "menu", aria_orientation: "vertical",
                    {items.iter().map(|item| rsx! { li { role: "menuitem", "{item}" } })}
                }
            }
        }
    }
}

/// DropdownMenu 组件。
#[component]
pub fn DropdownMenu(
    label: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let mut active_index = use_signal(|| 0_usize);
    let resolved_component_id = component_id.unwrap_or_else(|| "dropdown-menu".to_string());
    let trigger_id = next_field_id("dropdown-menu-trigger");
    let menu_id = format!("{trigger_id}-menu");
    let item_count = items.len();
    let current_active = if item_count == 0 {
        0
    } else {
        active_index().min(item_count - 1)
    };
    let variant = if disabled { "disabled" } else { "standard" };
    rsx! {
        div {
            class: "stitch-dropdown stitch-dropdown-menu-root",
            "data-component-id": resolved_component_id,
            "data-component-type": "dropdown-menu",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                match evt.key() {
                    dioxus::html::Key::Escape => {
                        evt.prevent_default();
                        ontoggle.call(false);
                    }
                    dioxus::html::Key::ArrowDown if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set((current_active + 1) % item_count);
                    }
                    dioxus::html::Key::ArrowUp if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index
                            .set((current_active + item_count - 1) % item_count);
                    }
                    dioxus::html::Key::Home if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set(0);
                    }
                    dioxus::html::Key::End if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set(item_count - 1);
                    }
                    dioxus::html::Key::Enter if open && item_count > 0 => {
                        evt.prevent_default();
                        if let Some(item) = items.get(current_active) {
                            onchoose.call(item.to_owned());
                            ontoggle.call(false);
                        }
                    }
                    _ => {}
                }
            },
            button { class: "btn-outline", id: trigger_id, r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "menu", aria_controls: if open && !disabled { Some(menu_id.as_str()) } else { None }, disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "{label}" }
            if open && !disabled {
                ul { class: "stitch-dropdown-menu dropdown-content menu", id: menu_id.as_str(), role: "menu", aria_orientation: "vertical",
                    {items.iter().enumerate().map(|(index, item)| {
                        let value = shared_str(item);
                        let selected = index == current_active;
                        rsx! {
                            li {
                                button {
                                    r#type: "button",
                                    role: "menuitem",
                                    tabindex: if selected { "0" } else { "-1" },
                                    onclick: move |_| {
                                        if disabled {
                                            return;
                                        }
                                        onchoose.call(value.to_string());
                                        ontoggle.call(false);
                                    },
                                    "{item}"
                                }
                            }
                        }
                    })}
                }
            }
        }
    }
}

/// Accordion 组件。
#[component]
pub fn Accordion(
    title: String,
    children: Element,
    open: bool,
    ontoggle: EventHandler<bool>,
    id: Option<String>,
    class: Option<String>,
    disabled: Option<bool>,
    description: Option<String>,
    variant: Option<String>,
    component_id: Option<String>,
) -> Element {
    let mut rendered_class = "stitch-accordion".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let base_id = id.as_deref().unwrap_or("stitch-accordion");
    let trigger_id = format!("{base_id}-trigger");
    let body_id = format!("{base_id}-body");
    let rendered_variant = variant.unwrap_or_else(|| "single".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if rendered_variant == "group" {
            "accordion-group".to_string()
        } else {
            "accordion-single".to_string()
        }
    });
    rsx! {
        section {
            class: rendered_class,
            id,
            "data-component-id": resolved_component_id,
            "data-component-type": "accordion",
            "data-component-variant": rendered_variant,
            button {
                r#type: "button",
                id: trigger_id,
                class: "stitch-accordion-trigger",
                aria_expanded: open.to_string(),
                aria_controls: if open { Some(body_id.as_str()) } else { None },
                disabled: disabled.unwrap_or(false),
                onclick: move |_| { if !disabled.unwrap_or(false) { ontoggle.call(!open); } },
                span { "{title}" }
                {Icon("expand_more", "material-symbols-outlined stitch-accordion-icon")}
            }
            if open {
                div { class: "stitch-accordion-body", id: body_id.as_str(), role: "region", aria_labelledby: trigger_id.as_str(),
                    if let Some(description) = description.filter(|text| !text.is_empty()) { p { class: "field-description kpi-note", "{description}" } }
                    {children}
                }
            }
        }
    }
}

/// Tabs 组件。
#[component]
pub fn Tabs(
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    id: Option<String>,
    class: Option<String>,
    aria_label: Option<String>,
    disabled: Option<bool>,
    variant: Option<String>,
    icons: Option<Vec<String>>,
    panels: Option<Vec<String>>,
    component_id: Option<String>,
) -> Element {
    let item_count = items.len();
    let mut rendered_class = "stitch-tabs".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let base_id = id.as_deref().unwrap_or("stitch-tabs");
    let accessible_label = aria_label.unwrap_or_else(|| "标签页".to_string());
    let rendered_variant = variant.unwrap_or_else(|| "horizontal".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if rendered_variant == "with-icon" {
            "tabs-with-icon".to_string()
        } else {
            "tabs-horizontal".to_string()
        }
    });
    let is_disabled = disabled.unwrap_or(false);
    let icons = icons.unwrap_or_default();
    let panels = panels.unwrap_or_default();
    let has_panels = !panels.is_empty();
    let active_index = items.iter().position(|item| item == &active).unwrap_or(0);
    let active_button_id = format!("{base_id}-tab-{active_index}");
    let active_panel_id = format!("{base_id}-panel-{active_index}");
    let keydown_items: std::rc::Rc<[String]> = items.into_boxed_slice().into();
    let tab_buttons = rsx! {
        {keydown_items.iter().enumerate().map(|(index, item)| {
            let label = item;
            let item = shared_str(label);
            let keydown_items_for_row = keydown_items.clone();
            let selected = item.as_ref() == active;
            let base_class = if rendered_variant == "with-icon" { "tab stitch-tab-with-icon" } else { "tab" };
            let class = if selected { format!("{base_class} tab-active") } else { base_class.to_string() };
            let button_id = format!("{base_id}-tab-{index}");
            let panel_id = format!("{base_id}-panel-{index}");
            let keydown_disabled = is_disabled;
            let icon = icons.get(index).cloned();
            rsx! {
                button {
                    class,
                    r#type: "button",
                    id: button_id,
                    role: "tab",
                    aria_selected: selected.to_string(),
                    aria_controls: panel_id,
                    tabindex: if selected { "0" } else { "-1" },
                    disabled: is_disabled,
                    onclick: move |_| { if !is_disabled { onchange.call(item.to_string()); } },
                    onkeydown: move |evt| {
                        if keydown_disabled { return; }
                        let next_index = match evt.key() {
                            dioxus::html::Key::ArrowRight => Some(if item_count == 0 { 0 } else { (index + 1) % item_count }),
                            dioxus::html::Key::ArrowLeft => Some(if item_count == 0 { 0 } else { (index + item_count - 1) % item_count }),
                            dioxus::html::Key::Home => Some(0),
                            dioxus::html::Key::End => Some(item_count.saturating_sub(1)),
                            _ => None,
                        };
                        if let Some(next_index) = next_index { if next_index < keydown_items_for_row.len() { let value = keydown_items_for_row[next_index].clone(); evt.prevent_default(); onchange.call(value); } }
                    },
                    if let Some(icon) = icon { {Icon(&icon, "material-symbols-outlined")} }
                    span { class: "stitch-tab-label", "{label}" }
                }
            }
        })}
    };
    let active_panel = panels.get(active_index).cloned().unwrap_or_default();
    if has_panels {
        rsx! {
            div { class: rendered_class, id, "data-component-id": resolved_component_id, "data-component-type": "tabs", "data-component-variant": rendered_variant,
                div { class: "stitch-tablist", role: "tablist", aria_orientation: "horizontal", aria_label: accessible_label, {tab_buttons} }
                div { class: "stitch-tab-panel", role: "tabpanel", id: active_panel_id, aria_labelledby: active_button_id, tabindex: "0",
                    p { class: "field-description kpi-note", "{active_panel}" }
                }
            }
        }
    } else {
        rsx! {
            div { class: rendered_class, id, role: "tablist", aria_orientation: "horizontal", aria_label: accessible_label, "data-component-id": resolved_component_id, "data-component-type": "tabs", "data-component-variant": rendered_variant, {tab_buttons} }
        }
    }
}

/// Breadcrumb 组件。
#[component]
pub fn Breadcrumb(items: Vec<String>) -> Element {
    let len = items.len();
    rsx! {
        nav { class: "stitch-breadcrumb", aria_label: "breadcrumb",
            {items.iter().enumerate().map(|(i, item)| {
                let is_current = i + 1 == len;
                rsx! {
                    span { aria_current: if is_current { Some("page") } else { None },
                        if i + 1 < len { "{item} / " } else { "{item}" }
                    }
                }
            })}
        }
    }
}

/// Drawer 组件。
#[component]
pub fn Drawer(
    title: String,
    children: Element,
    open: bool,
    ontoggle: EventHandler<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "drawer".to_string());
    let panel_id = next_field_id("drawer-panel");
    let variant = if disabled { "disabled" } else { "standard" };
    rsx! {
        div { class: "stitch-drawer", "data-component-id": resolved_component_id, "data-component-type": "drawer", "data-component-variant": variant, onkeydown: move |evt| {
                if disabled {
                    return;
                }
                if evt.key() == dioxus::html::Key::Escape { evt.prevent_default(); ontoggle.call(false); }
            },
            button { r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "dialog", aria_controls: if open && !disabled { Some(panel_id.as_str()) } else { None }, disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "{title}" }
            if open { aside { class: "stitch-drawer-panel", id: panel_id.as_str(), role: "dialog", aria_modal: "true", aria_label: title, {children} } }
        }
    }
}

/// Modal 组件。
#[component]
pub fn Modal(
    title: String,
    children: Element,
    open: bool,
    ontoggle: EventHandler<bool>,
    actions: Option<Element>,
    close_label: Option<String>,
    size: Option<String>,
    non_modal: Option<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let close_label = close_label.unwrap_or_else(|| "关闭".to_string());
    let non_modal = non_modal.unwrap_or(false);
    let size = match size.as_deref() {
        Some("sm") => "sm",
        Some("lg") => "lg",
        _ => "md",
    };
    let max_width = match size {
        "sm" => "360px",
        "lg" => "720px",
        _ => "520px",
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if non_modal {
            format!("modal-non-modal-{size}")
        } else {
            format!("modal-{size}")
        }
    });
    let dialog_class = if non_modal {
        format!("stitch-modal stitch-modal-{size} stitch-modal-non-modal")
    } else {
        format!("stitch-modal stitch-modal-{size}")
    };
    let title_id = next_field_id("modal-title");
    let dialog_id = next_field_id("modal-dialog");
    let variant = if disabled {
        format!("{size}-disabled")
    } else {
        size.to_string()
    };
    rsx! {
        div {
            class: "stitch-modal-wrap",
            "data-component-id": resolved_component_id,
            "data-component-type": "modal",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                if evt.key() == dioxus::html::Key::Escape {
                    evt.prevent_default();
                    ontoggle.call(false);
                }
            },
            button { r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "dialog", aria_controls: if open && !disabled { Some(dialog_id.as_str()) } else { None }, disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "{title}" }
            if open {
                div { class: dialog_class, id: dialog_id.as_str(), role: "dialog", aria_modal: if non_modal { "false" } else { "true" }, aria_label: title.as_str(), aria_labelledby: title_id.as_str(), style: format!("max-width:{max_width};width:min({max_width}, calc(100vw - 32px));"),
                    div { class: "modal-head", style: "display:flex;align-items:center;justify-content:space-between;gap:8px;",
                        h3 { class: "m-0", id: title_id.as_str(), "{title}" }
                        button { class: "btn-ghost", r#type: "button", aria_label: "关闭弹窗", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(false); }, "{close_label}" }
                    }
                    div { class: "modal-body", {children} }
                    if let Some(actions) = actions {
                        div { class: "modal-actions", style: "display:flex;gap:8px;justify-content:flex-end;margin-top:12px;", {actions} }
                    }
                }
            }
        }
    }
}

/// Tooltip 组件。
#[component]
pub fn Tooltip(label: String, tip: String, component_id: Option<String>) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "tooltip".to_string());
    let tip_id = next_field_id("tooltip-tip");
    rsx! {
        span {
            class: "stitch-tooltip",
            title: "{tip}",
            tabindex: "0",
            aria_describedby: tip_id.as_str(),
            "data-component-id": resolved_component_id,
            "data-component-type": "tooltip",
            "data-component-variant": "default",
            "{label}"
            span { class: "stitch-tooltip-tip", id: tip_id.as_str(), role: "tooltip", "{tip}" }
        }
    }
}

/// Toast 组件。
#[component]
pub fn Toast(
    message: String,
    title: Option<String>,
    variant: Option<String>,
    actions: Option<Element>,
    onclose: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let variant = variant.unwrap_or_else(|| "default".to_string());
    let variant = match variant.as_str() {
        "success" => "success",
        "error" => "error",
        "warning" => "warning",
        "info" => "info",
        _ => "default",
    };
    let icon = match variant {
        "success" => "check_circle",
        "error" => "error",
        "warning" => "warning",
        _ => "info",
    };
    let resolved_component_id = component_id.unwrap_or_else(|| format!("toast-{variant}"));
    let variant_attr = if disabled {
        format!("{variant}-disabled")
    } else {
        variant.to_string()
    };
    rsx! { div { class: format!("stitch-toast toast-{variant}"), role: if variant == "error" { "alert" } else { "status" }, "data-component-id": resolved_component_id, "data-component-type": "toast", "data-component-variant": variant_attr,
        {Icon(icon, "material-symbols-outlined")}
        div { class: "toast-body", if let Some(title) = title { strong { "{title}" } } p { class: "m-0", "{message}" } }
        if let Some(actions) = actions { div { class: "toast-actions", {actions} } }
        if let Some(onclose) = onclose { button { class: "btn-ghost", r#type: "button", aria_label: "关闭通知", disabled, onclick: move |evt| { if disabled { return; } onclose.call(evt); }, "×" } }
    } }
}

/// Alert 组件。
#[component]
pub fn Alert(
    message: String,
    title: Option<String>,
    variant: Option<String>,
    actions: Option<Element>,
    onclose: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let variant = variant.unwrap_or_else(|| "info".to_string());
    let variant = match variant.as_str() {
        "success" => "success",
        "warning" => "warning",
        "error" => "error",
        _ => "info",
    };
    let icon = match variant {
        "success" => "check_circle",
        "warning" => "warning",
        "error" => "error",
        _ => "info",
    };
    let resolved_component_id = component_id.unwrap_or_else(|| format!("alert-{variant}"));
    let tone_class = match variant {
        "success" => {
            "bg-light-surface-container-lowest border-light-tertiary text-light-on-surface"
        }
        "warning" => "bg-light-surface-container text-light-on-surface border-warning",
        "error" => "bg-light-error-container text-light-on-error-container border-light-error",
        _ => "bg-light-surface-container-low text-light-on-surface border-light-outline-variant",
    };
    let variant_attr = if disabled {
        format!("{variant}-disabled")
    } else {
        variant.to_string()
    };
    rsx! { div { class: format!("stitch-alert flex items-center justify-between gap-gutter-md border rounded-md px-gutter-md py-gutter-sm {tone_class}"), role: "alert", "data-component-id": resolved_component_id, "data-component-type": "alert", "data-component-variant": variant_attr,
        div { class: "flex items-center gap-gutter-sm min-w-0", {Icon(icon, "material-symbols-outlined text-title-md shrink-0")} div { class: "min-w-0", if let Some(title) = title { strong { "{title}" } } p { class: "m-0 font-body text-body-md", "{message}" } } }
        if let Some(actions) = actions { div { class: "flex items-center gap-gutter-xs shrink-0", {actions} } }
        if let Some(onclose) = onclose { button { class: "btn-ghost", r#type: "button", aria_label: "关闭提示", disabled, onclick: move |evt| { if disabled { return; } onclose.call(evt); }, "×" } }
    } }
}

/// Loading 组件。
#[component]
pub fn Loading(label: String, component_id: Option<String>) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "loading".to_string());
    rsx! { span { class: "stitch-loading", role: "status", aria_live: "polite", aria_busy: "true", "data-component-id": resolved_component_id, "data-component-type": "loading", "data-component-variant": "default", "{label}" } }
}

/// Skeleton 组件。
#[component]
pub fn Skeleton(component_id: Option<String>) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "skeleton".to_string());
    rsx! { div { class: "stitch-skeleton", aria_hidden: "true", "data-component-id": resolved_component_id, "data-component-type": "skeleton", "data-component-variant": "default" } }
}

/// Popover 组件。
#[component]
pub fn Popover(
    label: String,
    children: Element,
    open: bool,
    ontoggle: EventHandler<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "popover-disabled".to_string()
        } else if open {
            "popover-dark".to_string()
        } else {
            "popover-default".to_string()
        }
    });
    let panel_id = next_field_id("popover-panel");
    let variant = if disabled {
        "disabled"
    } else if open {
        "open"
    } else {
        "default"
    };
    rsx! {
        div {
            class: "stitch-popover",
            "data-component-id": resolved_component_id,
            "data-component-type": "popover",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                if evt.key() == dioxus::html::Key::Escape {
                    ontoggle.call(false);
                }
            },
            button { r#type: "button", class: "stitch-popover-trigger", aria_expanded: open.to_string(), aria_haspopup: "dialog", aria_controls: if open && !disabled { Some(panel_id.as_str()) } else { None }, disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "{label}" }
            if open && !disabled { div { class: "stitch-popover-panel", id: panel_id.as_str(), role: "dialog", aria_label: label.as_str(), {children} } }
        }
    }
}

/// ActionSheet 组件。
#[component]
pub fn ActionSheet(
    title: String,
    items: Vec<String>,
    open: bool,
    onchoose: EventHandler<String>,
    ontoggle: EventHandler<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    if !open {
        return rsx! {};
    }
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "action-sheet-default".to_string());
    let title_id = next_field_id("action-sheet-title");
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-action-sheet", "data-component-id": resolved_component_id, "data-component-type": "action-sheet", "data-component-variant": variant,
            div {
                class: "stitch-action-sheet-panel",
                role: "dialog",
                aria_modal: "true",
                aria_label: title.as_str(),
                aria_labelledby: title_id.as_str(),
                tabindex: "-1",
                onkeydown: move |evt| {
                    if disabled {
                        return;
                    }
                    if evt.key() == dioxus::html::Key::Escape {
                        ontoggle.call(false);
                    }
                },
                header { class: "action-sheet-title", id: title_id.as_str(), "{title}" }
                {items.iter().map(|item| {
                    let value = shared_str(item);
                    rsx! { button { class: "action-sheet-item", r#type: "button", disabled, onclick: move |_| { if disabled { return; } onchoose.call(value.to_string()); ontoggle.call(false); }, "{item}" } }
                })}
                button { class: "action-sheet-cancel", r#type: "button", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(false); }, "取消" }
            }
        }
    }
}

/// ConfirmDialog 组件。
#[component]
pub fn ConfirmDialog(
    title: String,
    description: String,
    confirm_label: String,
    cancel_label: Option<String>,
    open: bool,
    destructive: Option<bool>,
    ontoggle: EventHandler<bool>,
    onconfirm: EventHandler<MouseEvent>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    if !open {
        return rsx! {};
    }
    let disabled = disabled.unwrap_or(false);
    let cancel_label = cancel_label.unwrap_or_else(|| "取消".to_string());
    let destructive = destructive.unwrap_or(false);
    let confirm_class = if destructive {
        "px-gutter-md py-2 rounded-lg bg-light-error text-light-on-error font-label text-label-md"
    } else {
        "px-gutter-md py-2 rounded-lg bg-light-primary text-light-on-primary font-label text-label-md hover:bg-light-primary-container"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if destructive {
            "confirm-dialog-dark".to_string()
        } else {
            "confirm-dialog-default".to_string()
        }
    });
    let title_id = next_field_id("confirm-dialog-title");
    let variant = if disabled {
        "disabled"
    } else if destructive {
        "destructive"
    } else {
        "default"
    };
    rsx! {
        div {
            class: "stitch-confirm-dialog bg-light-surface-container-lowest border border-light-outline-variant rounded-xl p-gutter-lg flex flex-col gap-gutter-md shadow-sm max-w-md w-full",
            role: "alertdialog",
            aria_modal: "true",
            aria_label: title.as_str(),
            aria_labelledby: title_id.as_str(),
            "data-component-id": resolved_component_id,
            "data-component-type": "confirm-dialog",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                if evt.key() == dioxus::html::Key::Escape { ontoggle.call(false); }
            },
            div { class: "flex items-start gap-gutter-sm",
                div { class: "w-10 h-10 rounded-lg bg-light-error-container text-light-on-error-container flex items-center justify-center shrink-0", aria_hidden: "true",
                    {Icon("warning", "material-symbols-outlined text-title-lg")}
                }
                div { class: "flex flex-col gap-1",
                    h3 { class: "font-headline text-title-md text-light-on-surface", id: title_id.as_str(), "{title}" }
                    p { class: "font-body text-body-sm text-light-on-surface-variant", "{description}" }
                }
            }
            div { class: "flex items-center justify-end gap-gutter-xs flex-wrap",
                button { class: "px-gutter-md py-2 rounded-lg border border-light-outline-variant text-light-on-surface font-label text-label-md", r#type: "button", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(false); }, "{cancel_label}" }
                button { class: confirm_class, r#type: "button", disabled, onclick: move |evt| { if disabled { return; } onconfirm.call(evt); ontoggle.call(false); }, "{confirm_label}" }
            }
        }
    }
}

/// ContextMenu 组件。
#[component]
pub fn ContextMenu(
    label: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let mut active_index = use_signal(|| 0_usize);
    let resolved_component_id = component_id.unwrap_or_else(|| "context-menu".to_string());
    let trigger_id = next_field_id("context-menu-trigger");
    let menu_id = format!("{trigger_id}-menu");
    let item_count = items.len();
    let current_active = if item_count == 0 {
        0
    } else {
        active_index().min(item_count - 1)
    };
    let variant = if disabled {
        "disabled"
    } else if open {
        "open"
    } else {
        "default"
    };
    rsx! {
        div {
            class: "stitch-context-menu",
            "data-component-id": resolved_component_id,
            "data-component-type": "context-menu",
            "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                match evt.key() {
                    dioxus::html::Key::Escape => {
                        evt.prevent_default();
                        ontoggle.call(false);
                    }
                    dioxus::html::Key::ArrowDown if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set((current_active + 1) % item_count);
                    }
                    dioxus::html::Key::ArrowUp if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index
                            .set((current_active + item_count - 1) % item_count);
                    }
                    dioxus::html::Key::Home if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set(0);
                    }
                    dioxus::html::Key::End if open && item_count > 0 => {
                        evt.prevent_default();
                        active_index.set(item_count - 1);
                    }
                    dioxus::html::Key::Enter if open && item_count > 0 => {
                        evt.prevent_default();
                        if let Some(item) = items.get(current_active) {
                            onchoose.call(item.to_owned());
                            ontoggle.call(false);
                        }
                    }
                    _ => {}
                }
            },
            button {
                r#type: "button",
                id: trigger_id,
                aria_expanded: open.to_string(),
                aria_haspopup: "menu",
                aria_controls: if open && !disabled { Some(menu_id.as_str()) } else { None },
                disabled,
                onclick: move |_| { if disabled { return; } ontoggle.call(!open); },
                oncontextmenu: move |evt| {
                    evt.prevent_default();
                    if disabled {
                        return;
                    }
                    ontoggle.call(true);
                },
                "{label}"
            }
            if open && !disabled {
                ul { class: "stitch-dropdown-menu", id: menu_id.as_str(), role: "menu", aria_orientation: "vertical",
                    {items.iter().enumerate().map(|(index, item)| {
                        let value = shared_str(item);
                        let selected = index == current_active;
                        rsx! {
                            li {
                                button {
                                    r#type: "button",
                                    role: "menuitem",
                                    tabindex: if selected { "0" } else { "-1" },
                                    onclick: move |_| {
                                        if disabled {
                                            return;
                                        }
                                        onchoose.call(value.to_string());
                                        ontoggle.call(false);
                                    },
                                    "{item}"
                                }
                            }
                        }
                    })}
                }
            }
        }
    }
}

/// CommandPalette 组件。
#[component]
pub fn CommandPalette(
    query: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onquery: EventHandler<String>,
    onchoose: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let query_value = query.to_lowercase();
    let mut active_index = use_signal(|| 0_usize);
    if !open {
        return rsx! {};
    }
    let filtered_items: std::rc::Rc<[String]> = items
        .iter()
        .filter(|item| query_value.is_empty() || item.to_lowercase().contains(&query_value))
        .cloned()
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into();
    let item_count = filtered_items.len();
    let current_active = active_index().min(item_count.saturating_sub(1));
    let active_descendant = if item_count == 0 {
        None
    } else {
        Some(format!("command-palette-option-{current_active}"))
    };
    let resolved_component_id = component_id.unwrap_or_else(|| "command-palette".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-modal command-palette", role: "dialog", aria_modal: "true", aria_label: "全局命令面板", "data-component-id": resolved_component_id, "data-component-type": "command-palette", "data-component-variant": variant,
            onkeydown: move |evt| {
                if disabled {
                    return;
                }
                match evt.key() {
                    dioxus::html::Key::Escape => { evt.prevent_default(); ontoggle.call(false); }
                    dioxus::html::Key::ArrowDown => { evt.prevent_default(); if item_count > 0 { active_index.set((current_active + 1).min(item_count - 1)); } }
                    dioxus::html::Key::ArrowUp => { evt.prevent_default(); if item_count > 0 { active_index.set(current_active.saturating_sub(1)); } }
                    dioxus::html::Key::Enter => { if let Some(value) = filtered_items.get(current_active).cloned() { evt.prevent_default(); onchoose.call(value); ontoggle.call(false); } }
                    _ => {}
                }
            },
            input {
                class: "field-input",
                value: "{query}",
                placeholder: "搜索诊断指令、WASM 分包或 #[server] 端点…",
                aria_label: "搜索诊断",
                role: "combobox",
                aria_expanded: "true",
                aria_controls: "command-palette-list",
                aria_activedescendant: active_descendant,
                disabled,
                oninput: move |evt| { if disabled { return; } onquery.call(evt.value()); active_index.set(0); },
            }
            ul { class: "menu-sm", role: "listbox", id: "command-palette-list", aria_label: "诊断快捷指令",
                if filtered_items.is_empty() { li { class: "kpi-note", "无匹配" } }
                {filtered_items.iter().enumerate().map(|(index, item)| {
                    let value = shared_str(item);
                    let selected = index == current_active;
                    let class = if selected { "menu-item active" } else { "menu-item" };
                    rsx! { li { button { id: format!("command-palette-option-{index}"), class, r#type: "button", role: "option", aria_selected: selected.to_string(), disabled, onclick: move |_| { if disabled { return; } onchoose.call(value.to_string()); ontoggle.call(false); }, "{item}" } } }
                })}
            }
            button { class: "btn-ghost", r#type: "button", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(false); }, "ESC" }
        }
    }
}

/// Tour 组件。
#[component]
pub fn Tour(
    steps: Vec<String>,
    current: usize,
    open: bool,
    onchange: EventHandler<usize>,
    ontoggle: EventHandler<bool>,
    onfinish: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    if !open || steps.is_empty() {
        return rsx! {};
    }
    let current = current.min(steps.len() - 1);
    let at_end = current + 1 >= steps.len();
    let resolved_component_id = component_id.unwrap_or_else(|| "tour-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-tour", role: "dialog", aria_modal: "true", aria_label: "产品引导", "data-component-id": resolved_component_id, "data-component-type": "tour", "data-component-variant": variant,
            span { class: "badge", "{current + 1} / {steps.len()}" }
            p { class: "tour-message", "{steps[current]}" }
            div { class: "tour-actions",
                button { class: "btn-outline", r#type: "button", disabled: disabled || current == 0, onclick: move |_| { if disabled { return; } onchange.call(current.saturating_sub(1)); }, "上一步" }
                if at_end {
                    button { class: "btn-primary", r#type: "button", disabled, onclick: move |evt| {
                        if disabled {
                            return;
                        }
                        if let Some(onfinish) = onfinish {
                            onfinish.call(evt);
                        }
                        ontoggle.call(false);
                    }, "完成" }
                } else {
                    button { class: "btn-primary", r#type: "button", disabled, onclick: move |_| { if disabled { return; } onchange.call(current + 1); }, "下一步" }
                }
            }
        }
    }
}
