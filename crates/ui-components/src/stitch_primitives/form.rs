//! Stitch 原语 — 表单与输入域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::data::Badge;
use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIELD_ID: AtomicUsize = AtomicUsize::new(1);

pub(super) fn next_field_id(prefix: &str) -> String {
    format!(
        "{prefix}-auto-{}",
        NEXT_FIELD_ID.fetch_add(1, Ordering::Relaxed)
    )
}

/// 基础按钮。
///
/// `label` 为按钮文案；`disabled`/`loading` 禁用交互；`onclick` 向上抛出鼠标事件。
/// `variant` 支持 `primary` / `secondary` / `ghost` / `danger` / `icon` / `with-icon`；
/// `icon` 为图标名，`size` 支持 `sm/md/lg`，`class` 追加自定义 class。状态由调用方持有。
#[component]
pub fn Button(
    label: String,
    disabled: Option<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
    variant: Option<String>,
    icon: Option<String>,
    class: Option<String>,
    loading: Option<bool>,
    size: Option<String>,
    component_id: Option<String>,
) -> Element {
    let loading = loading.unwrap_or(false);
    let disabled = disabled.unwrap_or(false) || loading;
    let variant = variant.unwrap_or_else(|| "primary".to_string());
    let variant = match variant.as_str() {
        "secondary" => "secondary",
        "ghost" => "ghost",
        "danger" => "danger",
        "icon" => "icon",
        "with-icon" => "with-icon",
        _ => "primary",
    };
    let size = match size.as_deref() {
        Some("sm") => "sm",
        Some("lg") => "lg",
        _ => "md",
    };
    let mut rendered_class = button_variant_class(variant, disabled).to_string();
    match size {
        "sm" => rendered_class.push_str(" btn-sm"),
        "lg" => rendered_class.push_str(" btn-lg"),
        _ => {}
    }
    if let Some(extra_class) = class {
        if !extra_class.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra_class);
        }
    }
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if loading {
            format!("button-{variant}-loading")
        } else if disabled && variant == "primary" {
            "button-primary-disabled".to_string()
        } else {
            format!("button-{variant}")
        }
    });
    let component_variant = if loading {
        "loading"
    } else if disabled {
        "disabled"
    } else {
        variant
    };
    let icon = icon.unwrap_or_else(|| {
        if loading {
            "progress_activity".to_string()
        } else if variant == "icon" {
            "content_copy".to_string()
        } else {
            "terminal".to_string()
        }
    });
    let aria_label = if variant == "icon" {
        label.as_str()
    } else {
        ""
    };
    rsx! {
        button {
            class: rendered_class,
            r#type: "button",
            disabled,
            aria_busy: if loading { Some("true") } else { None },
            aria_label: if aria_label.is_empty() { None } else { Some(aria_label) },
            "data-component-id": resolved_component_id,
            "data-component-type": "button",
            "data-component-variant": component_variant,
            "data-component-size": size,
            onclick: move |event| {
                if button_click_blocked(disabled, loading) {
                    return;
                }
                if let Some(onclick) = onclick {
                    onclick.call(event);
                }
            },
            if variant == "icon" {
                {Icon(&icon, "material-symbols-outlined")}
            } else if variant == "with-icon" || loading {
                {Icon(&icon, "material-symbols-outlined")}
                span { if loading { "处理中…" } else { "{label}" } }
            } else {
                span { "{label}" }
            }
        }
    }
}

/// Button 点击是否应被阻止（disabled/loading 状态）。
pub(crate) fn button_click_blocked(disabled: bool, loading: bool) -> bool {
    disabled || loading
}

/// Input 输入事件是否应被阻止（disabled/readonly 状态）。
pub(crate) fn input_event_blocked(disabled: bool, readonly: bool) -> bool {
    disabled || readonly
}

/// Select 变更事件是否应被阻止（disabled/readonly 状态）。
pub(crate) fn select_change_blocked(disabled: bool, readonly: bool) -> bool {
    disabled || readonly
}

/// 通用交互动作是否应阻止（disabled 状态）。
pub(crate) fn action_blocked(disabled: bool) -> bool {
    disabled
}

/// Toggle/Checkbox/Radio/Slider 等控件是否应阻止事件（disabled 状态）。
pub(crate) fn toggle_event_blocked(disabled: bool) -> bool {
    action_blocked(disabled)
}

/// 跨端按钮契约：输出 `btn-*` 语义类（由共享 Tailwind 产物 / BASE_CSS 过渡层共同定义），
/// 不输出 Tailwind 生成类。variant 映射：primary/with-icon → `btn-primary`，
/// secondary → `btn-outline`，ghost → `btn-ghost`，danger → `btn-danger`，
/// icon → `btn-outline btn-icon`；disabled/loading 时保留对应 variant 类，弱化由 `:disabled` 规则承担。
pub(crate) fn button_variant_class(variant: &str, _disabled: bool) -> &'static str {
    match variant {
        "secondary" => "btn-outline",
        "ghost" => "btn-ghost",
        "danger" => "btn-danger",
        "icon" => "btn-outline btn-icon",
        "with-icon" => "btn-primary",
        _ => "btn-primary",
    }
}

/// 文本输入。
///
/// `label` + `value` + `placeholder` + `oninput` 构成受控输入；
/// `value` 由调用方保存，输入事件向上传递。`id`、`disabled`、`readonly`、
/// `required`、`error`、`description`、`icon`、`class`、`input_type` 可选。
#[component]
pub fn Input(
    label: String,
    value: String,
    placeholder: String,
    oninput: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    error: Option<String>,
    icon: Option<String>,
    class: Option<String>,
    required: Option<bool>,
    input_type: Option<String>,
    description: Option<String>,
    component_id: Option<String>,
) -> Element {
    let fallback_id = use_hook(|| next_field_id("input-field"));
    let id = Some(id.unwrap_or(fallback_id));
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let required = required.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|message| !message.is_empty());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "input-field-error".to_string()
        } else if disabled {
            "input-field-disabled".to_string()
        } else if readonly {
            "input-field-readonly".to_string()
        } else if icon.is_some() {
            "input-field-icon".to_string()
        } else {
            "input-field-text".to_string()
        }
    });
    let mut rendered_class = "field stitch-input-field".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled {
        rendered_class.push_str(" form-field-disabled");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let error_id = id.as_ref().map(|id| format!("{id}-error"));
    let description_id = id.as_ref().map(|id| format!("{id}-description"));
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let describedby = if has_error {
        error_id.as_deref()
    } else if has_description {
        description_id.as_deref()
    } else {
        None
    };
    rsx! { label { class: rendered_class, r#for: id.as_deref(), "data-component-id": resolved_component_id, "data-component-type": "input-field", "data-component-variant": if has_error { "error" } else if disabled { "disabled" } else if readonly { "readonly" } else { "text" },
        span { class: "field-label", "{label}" if required { span { class: "text-light-error", aria_hidden: "true", " *" } } }
        div { class: "input-field-control",
            if let Some(icon) = icon { {Icon(&icon, "material-symbols-outlined input-field-icon")} }
            input { class: "field-input", id, r#type: input_type.unwrap_or_else(|| "text".to_string()), value: "{value}", placeholder, disabled, readonly, required, aria_invalid: has_error.to_string(), aria_describedby: describedby, oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } oninput.call(evt.value()) } }
        }
        if let Some(error) = error.filter(|text| !text.is_empty()) { p { class: "form-field-message field-error text-light-error", id: error_id.as_deref(), role: "alert", "{error}" } } else if let Some(description) = description.filter(|text| !text.is_empty()) { p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" } }
    } }
}

/// Select 组件。
#[component]
pub fn Select(
    label: String,
    value: String,
    options: Vec<String>,
    onchange: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    required: Option<bool>,
    class: Option<String>,
    error: Option<String>,
    description: Option<String>,
    placeholder: Option<String>,
    component_id: Option<String>,
    multiple: Option<bool>,
) -> Element {
    let fallback_id = use_hook(|| next_field_id("select"));
    let id = Some(id.unwrap_or(fallback_id));
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let readonly = readonly.unwrap_or(false);
    let multiple = multiple.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if multiple {
            if has_error {
                "select-multiple-error".to_string()
            } else if disabled.unwrap_or(false) {
                "select-multiple-disabled".to_string()
            } else if readonly {
                "select-multiple-readonly".to_string()
            } else {
                "select-multiple".to_string()
            }
        } else if has_error {
            "select-native-error".to_string()
        } else if disabled.unwrap_or(false) {
            "select-native-disabled".to_string()
        } else if readonly {
            "select-native-readonly".to_string()
        } else {
            "select-native".to_string()
        }
    });
    let mut rendered_class = "field stitch-select".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled.unwrap_or(false) {
        rendered_class.push_str(" form-field-disabled");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let error_id = id.as_ref().map(|id| format!("{id}-error"));
    let description_id = id.as_ref().map(|id| format!("{id}-description"));
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let describedby = if has_error {
        error_id.as_deref()
    } else if has_description {
        description_id.as_deref()
    } else {
        None
    };
    let selected_values: Vec<String> = if multiple {
        value
            .split(',')
            .map(|item| item.trim().to_string())
            .filter(|item| !item.is_empty())
            .collect()
    } else {
        Vec::new()
    };
    let variant = if multiple {
        if has_error {
            "multiple-error"
        } else if disabled.unwrap_or(false) {
            "multiple-disabled"
        } else if readonly {
            "multiple-readonly"
        } else {
            "multiple"
        }
    } else if has_error {
        "error"
    } else if disabled.unwrap_or(false) {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "native"
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: if multiple { None } else { id.as_deref() },
            "data-component-id": resolved_component_id,
            "data-component-type": "select",
            "data-component-variant": variant,
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            if multiple {
                div {
                    class: "field-input stitch-select-multiple",
                    id: id.as_deref(),
                    role: "group",
                    aria_invalid: has_error.to_string(),
                    aria_readonly: readonly.to_string(),
                    aria_describedby: describedby,
                    {options.iter().map(|option| {
                        let option_label = option.as_str();
                        let is_selected = selected_values.iter().any(|item| item == option);
                        let mut next: Vec<&str> = selected_values.iter().map(String::as_str).collect();
                        if let Some(pos) = next.iter().position(|item| *item == option_label) {
                            next.remove(pos);
                        } else {
                            next.push(option_label);
                        }
                        let next_value = next.join(",");
                        rsx! {
                            span { class: "stitch-select-multiple-option",
                                input {
                                    r#type: "checkbox",
                                    checked: is_selected,
                                    disabled: disabled.unwrap_or(false),
                                    aria_label: option_label,
                                    onchange: move |_| {
                                        if readonly || disabled.unwrap_or(false) {
                                            return;
                                        }
                                        onchange.call(String::from(next_value.as_str()));
                                    },
                                }
                                span { "{option_label}" }
                            }
                        }
                    })}
                }
            } else {
                select {
                    class: "field-input",
                    id: id.as_deref().map(ToOwned::to_owned),
                    value: "{value}",
                    disabled: disabled.unwrap_or(false),
                    required: required.unwrap_or(false),
                    aria_invalid: has_error.to_string(),
                    aria_readonly: readonly.to_string(),
                    aria_describedby: describedby,
                    onchange: move |evt| {
                        if select_change_blocked(disabled.unwrap_or(false), readonly) {
                            return;
                        }
                        onchange.call(evt.value());
                    },
                    if let Some(placeholder) = placeholder.filter(|text| !text.is_empty()) {
                        option { value: "", selected: value.is_empty(), disabled: required.unwrap_or(false), "{placeholder}" }
                    }
                    {options.iter().map(|option| {
                        let selected = *option == value;
                        rsx! { option { value: "{option}", selected, "{option}" } }
                    })}
                }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), role: "alert", "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" }
            }
        }
    }
}

/// Checkbox 组件。
#[component]
pub fn Checkbox(
    label: String,
    checked: bool,
    onchange: EventHandler<bool>,
    id: Option<String>,
    disabled: Option<bool>,
    required: Option<bool>,
    class: Option<String>,
    description: Option<String>,
    component_id: Option<String>,
) -> Element {
    let mut rendered_class = "stitch-checkbox".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let component_variant = if checked { "checked" } else { "standard" };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if checked {
            "checkbox-checked".to_string()
        } else {
            "checkbox-standard".to_string()
        }
    });
    let field_id = id.unwrap_or_else(|| next_field_id("checkbox"));
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "checkbox",
            "data-component-variant": component_variant,
            "data-has-description": has_description.to_string(),
            input { r#type: "checkbox", id: field_id, checked, disabled: disabled.unwrap_or(false), required: required.unwrap_or(false), onchange: move |evt| { if toggle_event_blocked(disabled.unwrap_or(false)) { return; } onchange.call(evt.checked()) } }
            span { class: "checkbox-text",
                span { class: "checkbox-label", "{label}" }
                if let Some(description) = description.filter(|text| !text.is_empty()) { span { class: "field-description kpi-note", "{description}" } }
            }
        }
    }
}

/// Radio 组件。
#[component]
pub fn Radio(
    label: String,
    checked: bool,
    name: String,
    onchange: EventHandler<bool>,
    id: Option<String>,
    disabled: Option<bool>,
    class: Option<String>,
    description: Option<String>,
    component_id: Option<String>,
) -> Element {
    let mut rendered_class = "stitch-radio".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let resolved_component_id = component_id.unwrap_or_else(|| "radio-standard".to_string());
    let field_id = id.unwrap_or_else(|| next_field_id("radio"));
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "radio",
            "data-component-variant": "standard",
            "data-has-description": has_description.to_string(),
            input { r#type: "radio", id: field_id, checked, name, disabled: disabled.unwrap_or(false), onchange: move |evt| { if toggle_event_blocked(disabled.unwrap_or(false)) { return; } onchange.call(evt.checked()) } }
            span { class: "radio-text",
                span { class: "radio-label", "{label}" }
                if let Some(description) = description.filter(|text| !text.is_empty()) { span { class: "field-description kpi-note", "{description}" } }
            }
        }
    }
}

/// Toggle 组件。
#[component]
pub fn Toggle(
    label: String,
    checked: bool,
    onchange: EventHandler<bool>,
    id: Option<String>,
    disabled: Option<bool>,
    description: Option<String>,
    class: Option<String>,
    component_id: Option<String>,
) -> Element {
    let mut rendered_class = "stitch-toggle".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let has_description = description.is_some();
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_description {
            "toggle-with-description".to_string()
        } else if checked {
            "toggle-standard-on".to_string()
        } else {
            "toggle-standard".to_string()
        }
    });
    let field_id = id.unwrap_or_else(|| next_field_id("toggle"));
    rsx! {
        label { class: rendered_class, "data-component-id": resolved_component_id, "data-component-type": "toggle", "data-component-variant": if has_description { "description" } else if checked { "on" } else { "standard" },
            input { r#type: "checkbox", id: field_id, checked, disabled: disabled.unwrap_or(false), onchange: move |evt| { if toggle_event_blocked(disabled.unwrap_or(false)) { return; } onchange.call(evt.checked()) } }
            span { class: "toggle-text", span { class: "toggle-label", "{label}" } if let Some(description) = description { span { class: "toggle-description kpi-note", "{description}" } } }
        }
    }
}

/// Slider 组件。
#[component]
pub fn Slider(
    label: String,
    value: String,
    min: Option<String>,
    max: Option<String>,
    oninput: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    required: Option<bool>,
    step: Option<String>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    show_value: Option<bool>,
    ticks: Option<Vec<String>>,
    component_id: Option<String>,
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let mut rendered_class = "field stitch-slider".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled.unwrap_or(false) {
        rendered_class.push_str(" form-field-disabled");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "slider-error".to_string()
        } else if disabled.unwrap_or(false) {
            "slider-disabled".to_string()
        } else if ticks.as_ref().is_some_and(|ticks| !ticks.is_empty()) {
            "slider-discrete".to_string()
        } else {
            "slider-continuous".to_string()
        }
    });
    let field_id = id.unwrap_or_else(|| next_field_id("slider"));
    let error_id = format!("{field_id}-error");
    let description_id = format!("{field_id}-description");
    let list_id = format!("{field_id}-ticks");
    let ticks = ticks.unwrap_or_default();
    let has_ticks = !ticks.is_empty();
    let list = if has_ticks {
        Some(list_id.as_str())
    } else {
        None
    };
    let describedby = if has_error {
        Some(error_id.as_str())
    } else if description.as_ref().is_some_and(|text| !text.is_empty()) {
        Some(description_id.as_str())
    } else {
        None
    };
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "slider",
            "data-component-variant": if has_error { "error" } else if disabled.unwrap_or(false) { "disabled" } else if has_ticks { "discrete" } else { "continuous" },
            div { class: "slider-header",
                span { class: "field-label", "{label}" }
                if show_value.unwrap_or(false) { span { class: "slider-value", "{value}" } }
            }
            input {
                class: "slider-input",
                r#type: "range",
                id: field_id,
                value: "{value}",
                min: min.unwrap_or_else(|| "0".into()),
                max: max.unwrap_or_else(|| "100".into()),
                step: step.unwrap_or_else(|| "1".into()),
                disabled: disabled.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                list,
                oninput: move |evt| { if toggle_event_blocked(disabled.unwrap_or(false)) { return; } oninput.call(evt.value()) },
            }
            if has_ticks {
                datalist { id: list_id.as_str(), {ticks.iter().map(|tick| rsx! { option { value: "{tick}" } })} }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_str(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_str(), "{description}" }
            }
        }
    }
}

/// Textarea 组件。
#[component]
pub fn Textarea(
    label: String,
    value: String,
    placeholder: String,
    rows: Option<u32>,
    oninput: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    required: Option<bool>,
    readonly: Option<bool>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    max_length: Option<usize>,
    show_counter: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "textarea-error".to_string()
        } else if disabled.unwrap_or(false) {
            "textarea-disabled".to_string()
        } else {
            "textarea-default".to_string()
        }
    });
    let rendered_variant = if has_error {
        "error"
    } else if disabled.unwrap_or(false) {
        "disabled"
    } else {
        "default"
    };
    let mut rendered_class = "field stitch-textarea".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled.unwrap_or(false) {
        rendered_class.push_str(" form-field-disabled");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let field_id = id.unwrap_or_else(|| next_field_id("textarea"));
    let error_id = format!("{field_id}-error");
    let description_id = format!("{field_id}-description");
    let counter_id = format!("{field_id}-counter");
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let show_counter = show_counter.unwrap_or(false);
    let char_count = value.chars().count();
    let counter_max = max_length.unwrap_or(200);
    let mut describedby_parts: Vec<&str> = Vec::new();
    if has_error {
        describedby_parts.push(error_id.as_str());
    } else if has_description {
        describedby_parts.push(description_id.as_str());
    }
    if show_counter {
        describedby_parts.push(counter_id.as_str());
    }
    let describedby = if describedby_parts.is_empty() {
        None
    } else {
        Some(describedby_parts.join(" "))
    };
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "textarea",
            "data-component-variant": rendered_variant,
            div { class: "textarea-header",
                span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
                if show_counter { span { class: "textarea-counter field-description", id: counter_id.as_str(), "{char_count} / {counter_max}" } }
            }
            textarea {
                class: "field-input",
                id: field_id,
                value: "{value}",
                placeholder: "{placeholder}",
                rows: rows.unwrap_or(4),
                maxlength: max_length,
                disabled: disabled.unwrap_or(false),
                readonly: readonly.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                oninput: move |evt| { if input_event_blocked(disabled.unwrap_or(false), readonly.unwrap_or(false)) { return; } oninput.call(evt.value()) },
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_str(), role: "status", "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_str(), "{description}" }
            }
        }
    }
}

/// NumberInput 组件。
#[component]
pub fn NumberInput(
    label: String,
    value: i64,
    min: Option<i64>,
    max: Option<i64>,
    step: Option<i64>,
    onchange: EventHandler<i64>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let blocked = disabled || readonly;
    let step = step.unwrap_or(1).max(1);
    let can_decrement = !blocked && min.is_none_or(|min| value > min);
    let can_increment = !blocked && max.is_none_or(|max| value < max);
    let decremented = apply_bounds(value.saturating_sub(step), min, max);
    let incremented = apply_bounds(value.saturating_add(step), min, max);
    let resolved_component_id = component_id.unwrap_or_else(|| "number-input-default".to_string());
    let field_id = next_field_id("number-input");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div {
            class: "stitch-number-input inline-flex items-center border border-light-outline-variant bg-light-surface-container-lowest rounded-md overflow-hidden",
            "data-component-id": resolved_component_id,
            "data-component-type": "number-input",
            "data-component-variant": variant,
            button { class: "px-gutter-sm py-gutter-xs bg-light-surface-container-low text-light-on-surface border-r border-light-outline-variant disabled:opacity-50", r#type: "button", aria_label: "减少数值", disabled: !can_decrement, onclick: move |_| { if blocked { return; } onchange.call(decremented); },
                {Icon("remove", "material-symbols-outlined text-title-md")}
            }
            input {
                r#type: "number",
                id: field_id,
                aria_label: label,
                value: value.to_string(),
                min,
                max,
                step,
                disabled,
                readonly,
                class: "w-14 text-center bg-transparent border-0 py-1 font-code text-code-md text-light-on-surface tabular-nums",
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    if let Ok(next) = evt.value().parse::<i64>() {
                        onchange.call(apply_bounds(next, min, max));
                    }
                },
            }
            button { class: "px-gutter-sm py-gutter-xs bg-light-surface-container-low text-light-on-surface border-l border-light-outline-variant disabled:opacity-50", r#type: "button", aria_label: "增加数值", disabled: !can_increment, onclick: move |_| { if blocked { return; } onchange.call(incremented); },
                {Icon("add", "material-symbols-outlined text-title-md")}
            }
        }
    }
}

pub(crate) fn apply_bounds(value: i64, min: Option<i64>, max: Option<i64>) -> i64 {
    let value = min.map_or(value, |min| value.max(min));
    max.map_or(value, |max| value.min(max))
}

/// FormField 组件。
#[component]
pub fn FormField(
    label: String,
    help: Option<String>,
    error: Option<String>,
    required: Option<bool>,
    children: Element,
    component_id: Option<String>,
) -> Element {
    let required = required.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|message| !message.is_empty());
    let class = if has_error {
        "stitch-form-field field form-field-error"
    } else {
        "stitch-form-field field"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| "form-field-default".to_string());
    rsx! {
        div { class, "data-component-id": resolved_component_id, "data-component-type": "form-field", "data-component-variant": if has_error { "error" } else { "default" },
            span { class: "field-label", "{label}" if required { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            {children}
            if let Some(error) = error {
                if !error.is_empty() { p { class: "form-field-message text-light-error", role: "alert", "{error}" } }
            } else if let Some(help) = help {
                if !help.is_empty() { p { class: "form-field-message kpi-note", "{help}" } }
            }
        }
    }
}

/// Combobox 组件。
#[component]
pub fn Combobox(
    value: String,
    options: Vec<String>,
    open: bool,
    placeholder: Option<String>,
    onchange: EventHandler<String>,
    ontoggle: EventHandler<bool>,
    oninput: EventHandler<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let query = value.to_lowercase();
    let visible_options = options
        .iter()
        .filter(|option| query.is_empty() || option.to_lowercase().contains(&query))
        .cloned()
        .collect::<Vec<_>>();
    let placeholder = placeholder.unwrap_or_else(|| "输入或选择…".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "combobox-disabled".to_string()
        } else if readonly {
            "combobox-readonly".to_string()
        } else if value.is_empty() {
            "combobox-default".to_string()
        } else {
            "combobox-dark".to_string()
        }
    });
    let field_id = next_field_id("combobox");
    let listbox_id = format!("{field_id}-listbox");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else if value.is_empty() {
        "default"
    } else {
        "filled"
    };
    rsx! {
        div { class: "stitch-combobox", "data-component-id": resolved_component_id, "data-component-type": "combobox", "data-component-variant": variant,
            input {
                r#type: "text",
                class: "field-input",
                id: field_id,
                role: "combobox",
                value: "{value}",
                placeholder,
                disabled,
                readonly,
                aria_expanded: open.to_string(),
                aria_haspopup: "listbox",
                aria_autocomplete: "list",
                aria_controls: if open { Some(listbox_id.as_str()) } else { None },
                oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } oninput.call(evt.value()); ontoggle.call(true); },
                onfocus: move |_| { if input_event_blocked(disabled, readonly) { return; } ontoggle.call(true); },
            }
            button { class: "stitch-combobox-toggle", r#type: "button", aria_label: if open { "收起选项" } else { "展开选项" }, disabled, onclick: move |_| { if input_event_blocked(disabled, readonly) { return; } ontoggle.call(!open); },
                {Icon(if open { "expand_less" } else { "expand_more" }, "material-symbols-outlined")}
            }
            if open && !disabled && !readonly {
                ul { class: "stitch-dropdown-menu", id: listbox_id.as_str(), role: "listbox",
                    if visible_options.is_empty() {
                        li { class: "kpi-note", "无匹配选项" }
                    } else {
                        {visible_options.iter().map(|option| {
                            let option_value = shared_str(option);
                            let selected = option.to_lowercase() == query;
                            rsx! {
                                li {
                                    button { r#type: "button", role: "option", aria_selected: selected.to_string(), onclick: move |_| { if input_event_blocked(disabled, readonly) { return; } onchange.call(option_value.to_string()); ontoggle.call(false); }, "{option}" }
                                }
                            }
                        })}
                    }
                }
            }
        }
    }
}

/// 验证码输入。
///
/// `value` 为完整验证码；`length`（1..12，默认 6）；`disabled`；`onchange`
/// 输出整个验证码。清空格保持后续字符位置不变。
#[component]
pub fn OtpInput(
    value: String,
    length: Option<usize>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    onchange: EventHandler<String>,
    component_id: Option<String>,
) -> Element {
    let length = length.unwrap_or(6).clamp(1, 12);
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let slots = (0..length)
        .map(|index| {
            value
                .chars()
                .nth(index)
                .filter(|character| *character != ' ')
                .map(|character| character.to_string())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();
    let resolved_component_id = component_id.unwrap_or_else(|| "otp-input-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-otp-input", role: "group", aria_label: "验证码输入", "data-component-id": resolved_component_id, "data-component-type": "otp-input", "data-component-variant": variant,
            {slots.iter().enumerate().map(|(index, slot_value)| {
                let current = shared_str(&value);
                let slot_value = shared_str(slot_value);
                rsx! {
                    input {
                        key: "{index}",
                        class: "otp-slot",
                        r#type: "text",
                        value: "{slot_value}",
                        disabled,
                        readonly,
                        aria_label: format!("验证码第 {} 位", index + 1),
                        inputmode: "numeric",
                        pattern: "[0-9]*",
                        maxlength: "1",
                        autocomplete: "one-time-code",
                        oninput: move |evt| {
                            if input_event_blocked(disabled, readonly) {
                                return;
                            }
                            let next = replace_otp_character(&current, index, &evt.value());
                            onchange.call(next);
                        },
                    }
                }
            })}
        }
    }
}

pub(crate) fn replace_otp_character(current: &str, index: usize, incoming: &str) -> String {
    let mut chars = current.chars().collect::<Vec<_>>();
    if incoming.is_empty() {
        if index < chars.len() {
            // 清空当前格而不是移除字符，避免后续字符向前挪动。
            chars[index] = ' ';
        }
    } else if let Some(character) = incoming.chars().last() {
        while chars.len() <= index {
            chars.push(' ');
        }
        chars[index] = character;
    }
    chars.into_iter().collect::<String>().trim_end().to_string()
}

/// 密码强度。
///
/// `value` 为待评估密码；`min_length` 为最少字符数（按 Unicode 字符计，默认 8）。
/// 评分与 checklist 只作提示，不负责实际密码校验。
#[component]
pub fn PasswordStrength(
    value: String,
    min_length: Option<usize>,
    component_id: Option<String>,
) -> Element {
    let min_length = min_length.unwrap_or(8).max(1);
    let score = password_strength_score(&value, min_length);
    let level = match score {
        0 => "empty",
        1 => "weak",
        2 => "fair",
        3 => "good",
        _ => "strong",
    };
    let label = match level {
        "empty" => "未输入",
        "weak" => "弱",
        "fair" => "一般",
        "good" => "良好",
        _ => "强",
    };
    let percent = score * 25;
    let resolved_component_id =
        component_id.unwrap_or_else(|| "password-strength-default".to_string());
    rsx! {
        div { class: format!("stitch-password-strength password-strength-{level}"), "data-component-id": resolved_component_id, "data-component-type": "password-strength", "data-component-variant": level,
            div { class: "flex items-center justify-between", span { class: "kpi-note", "密码强度" } span { class: "font-label", "{label}" } }
            div { class: "stitch-password-strength-meter", role: "meter", aria_valuenow: score.to_string(), aria_valuemin: "0", aria_valuemax: "4", aria_label: "密码强度",
                div { class: "stitch-password-strength-fill", style: format!("width: {percent}%;") }
            }
            ul { class: "password-strength-checks",
                li { class: if value.chars().count() >= min_length { "done" } else { "" }, "至少 {min_length} 个字符" }
                li { class: if has_uppercase_and_lowercase(&value) { "done" } else { "" }, "大小写字母" }
                li { class: if value.chars().any(|c| c.is_ascii_digit()) { "done" } else { "" }, "数字" }
                li { class: if value.chars().any(|c| !c.is_ascii_alphanumeric()) { "done" } else { "" }, "符号" }
            }
        }
    }
}

pub(crate) fn password_strength_score(value: &str, min_length: usize) -> u32 {
    if value.is_empty() {
        return 0;
    }
    let mut score = 0;
    if value.chars().count() >= min_length {
        score += 1;
    }
    if value.chars().count() >= min_length.saturating_add(4) {
        score += 1;
    }
    if has_uppercase_and_lowercase(value) {
        score += 1;
    }
    if value.chars().any(|c| c.is_ascii_digit()) {
        score += 1;
    }
    if value.chars().any(|c| !c.is_ascii_alphanumeric()) {
        score += 1;
    }
    score.clamp(1, 4)
}

pub(crate) fn has_uppercase_and_lowercase(value: &str) -> bool {
    value.chars().any(|c| c.is_ascii_lowercase()) && value.chars().any(|c| c.is_ascii_uppercase())
}

/// TagInput 组件。
#[component]
pub fn TagInput(
    tags: Vec<String>,
    value: String,
    placeholder: Option<String>,
    oninput: EventHandler<String>,
    onadd: EventHandler<String>,
    onremove: EventHandler<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let placeholder = placeholder.unwrap_or_else(|| "输入标签按回车...".to_string());
    let can_add = !disabled && !readonly && !value.trim().is_empty();
    let keydown_value = shared_str(&value);
    let click_value = keydown_value.clone();
    let resolved_component_id = component_id.unwrap_or_else(|| "tag-input-default".to_string());
    let field_id = next_field_id("tag-input");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-tag-input", "data-component-id": resolved_component_id, "data-component-type": "tag-input", "data-component-variant": variant,
            div { class: "tag-list",
                {tags.iter().map(|item| {
                    let tag = shared_str(item);
                    rsx! { span { class: "stitch-tag", key: "{item}", Badge { label: item.to_string() } button { r#type: "button", aria_label: format!("移除标签 {item}"), disabled, onclick: move |_| { if input_event_blocked(disabled, readonly) { return; } onremove.call(tag.to_string()); }, "×" } } }
                })}
            }
            div { class: "tag-input-row",
                input {
                    class: "field-input",
                    id: field_id,
                    value: "{value}",
                    placeholder,
                    aria_label: "添加标签",
                    disabled,
                    readonly,
                    oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } oninput.call(evt.value()); },
                    onkeydown: move |evt| { if evt.key() == dioxus::html::Key::Enter { evt.prevent_default(); if input_event_blocked(disabled, readonly) { return; } let tag = keydown_value.trim().to_string(); if !tag.is_empty() { onadd.call(tag); } } },
                }
                button { class: "btn-outline", r#type: "button", disabled: !can_add, onclick: move |_| { if input_event_blocked(disabled, readonly) { return; } let tag = click_value.trim().to_string(); if !tag.is_empty() { onadd.call(tag); } }, "添加" }
            }
        }
    }
}

/// Rating 组件。
#[component]
pub fn Rating(
    value: u32,
    max: Option<u32>,
    aria_label: Option<String>,
    onchange: EventHandler<u32>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let max = max.unwrap_or(5).clamp(1, 10);
    let value = value.clamp(0, max);
    let aria_label = aria_label.unwrap_or_else(|| "评分".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "rating-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-rating", role: "radiogroup", aria_label, aria_orientation: "horizontal", aria_disabled: if disabled || readonly { Some("true") } else { None }, "data-component-id": resolved_component_id, "data-component-type": "rating", "data-component-variant": variant,
            {(1..=max).map(|n| {
                let selected = n <= value;
                let checked = n == value;
                rsx! {
                    button {
                        class: if selected { "rating-star selected" } else { "rating-star" },
                        r#type: "button",
                        role: "radio",
                        aria_checked: checked.to_string(),
                        tabindex: if disabled || readonly { "-1" } else if checked { "0" } else { "-1" },
                        aria_label: format!("{n} / {max}"),
                        disabled,
                        onclick: move |_| {
                            if input_event_blocked(disabled, readonly) {
                                return;
                            }
                            onchange.call(n);
                        },
                        if checked { "★" } else if selected { "★" } else { "☆" }
                    }
                }
            })}
        }
    }
}

/// SearchBar 组件。
#[component]
pub fn SearchBar(
    value: String,
    placeholder: String,
    oninput: EventHandler<String>,
    onclear: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let show_clear = !disabled && !readonly && !value.is_empty() && onclear.is_some();
    let data_variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else if value.is_empty() {
        "default"
    } else {
        "filled"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if value.is_empty() {
            "search-bar-default".to_string()
        } else {
            "search-bar-filled".to_string()
        }
    });
    let field_id = next_field_id("search-bar");
    rsx! {
        div {
            class: "stitch-search-bar w-80 max-w-full flex items-center gap-2 px-3 py-2 rounded-lg bg-light-surface-container-lowest border border-light-outline-variant focus-within:border-light-primary focus-within:ring-2 focus-within:ring-light-primary",
            role: "search",
            "data-component-id": resolved_component_id,
            "data-component-type": "search-bar",
            "data-component-variant": data_variant,
            {Icon("search", "material-symbols-outlined text-light-on-surface-variant text-lg")}
            input {
                r#type: "search",
                id: field_id,
                aria_label: "搜索",
                placeholder,
                value: "{value}",
                disabled,
                readonly,
                class: "flex-1 min-w-0 bg-transparent border-0 p-0 font-body text-body-md text-light-on-surface focus:ring-0",
                oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } oninput.call(evt.value()) },
            }
            kbd { class: "hidden sm:inline px-1.5 py-0.5 rounded bg-light-surface-container-low border border-light-outline-variant font-code text-code-sm text-light-on-surface-variant", "⌘K" }
            if show_clear {
                button {
                    class: "inline-flex items-center justify-center w-6 h-6 rounded-full bg-light-surface-container text-light-on-surface-variant",
                    r#type: "button",
                    aria_label: "清空搜索",
                    onclick: move |evt| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        if let Some(onclear) = onclear {
                            onclear.call(evt);
                        }
                    },
                    {Icon("close", "material-symbols-outlined text-sm")}
                }
            }
        }
    }
}

/// Avatar 组件。
#[component]
pub fn Avatar(label: String, initials: Option<String>) -> Element {
    let text = initials.unwrap_or_else(|| label.chars().take(2).collect());
    rsx! { span { class: "stitch-avatar", role: "img", aria_label: label, "{text}" } }
}

/// AvatarGroup 组件。
#[component]
pub fn AvatarGroup(
    names: Vec<String>,
    max: Option<usize>,
    component_id: Option<String>,
) -> Element {
    let max = max.unwrap_or(4).max(1);
    let shown = names.iter().take(max).collect::<Vec<_>>();
    let extra = names.len().saturating_sub(shown.len());
    let resolved_component_id = component_id.unwrap_or_else(|| "avatar-group-default".to_string());
    rsx! {
        div { class: "stitch-avatar-group", role: "group", aria_label: "参与者", "data-component-id": resolved_component_id, "data-component-type": "avatar-group", "data-component-variant": "default",
            {shown.iter().map(|name| {
                let name = shared_str(name);
                rsx! { Avatar { label: name.to_string() } }
            })}
            if extra > 0 { span { class: "stitch-avatar avatar-extra", aria_label: format!("另有 {extra} 人"), "+{extra}" } }
        }
    }
}

/// Kbd 组件。
#[component]
pub fn Kbd(
    keys: Vec<String>,
    separator: Option<String>,
    aria_label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let separator = separator.unwrap_or_else(|| "+".to_string());
    let aria_label = aria_label.unwrap_or_else(|| keys.join(&separator));
    let resolved_component_id = component_id.unwrap_or_else(|| "kbd-combo".to_string());
    rsx! {
        kbd { class: "stitch-kbd", aria_label, "data-component-id": resolved_component_id, "data-component-type": "kbd", "data-component-variant": "default",
            {keys.iter().enumerate().map(|(index, key)| rsx! {
                span { key: "{index}",
                    if index > 0 { span { class: "kbd-separator", aria_hidden: "true", "{separator}" } }
                    kbd { class: "kbd kbd-xs", "{key}" }
                }
            })}
        }
    }
}

/// 高级域的 crate 内 helper 再导出：保持既有 `super::form::*` 测试导入路径不变（仅测试用）。
#[cfg(test)]
pub(crate) use super::form_advanced::{
    credit_card_brand, days_in_month, is_leap_year, parse_month, shift_month, weekday,
};
