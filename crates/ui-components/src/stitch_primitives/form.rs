//! Stitch 原语 — 表单与输入域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::data::Badge;
use super::shared_str;
use dioxus::prelude::*;

/// 基础按钮。
///
/// `label` 为按钮文案；`disabled` 禁用；`onclick` 向上抛出鼠标事件。
/// `variant` 支持 `primary` / `secondary` / `icon` / `with-icon`；
/// `icon` 为图标名，`class` 追加自定义 class。状态由调用方持有。
#[component]
pub fn Button(
    label: String,
    disabled: Option<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
    variant: Option<String>,
    icon: Option<String>,
    class: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let variant = variant.unwrap_or_else(|| "primary".to_string());
    let variant = match variant.as_str() {
        "secondary" => "secondary",
        "icon" => "icon",
        "with-icon" => "with-icon",
        _ => "primary",
    };
    let mut rendered_class = button_variant_class(variant, disabled).to_string();
    if let Some(extra_class) = class {
        if !extra_class.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra_class);
        }
    }
    let component_id = if disabled && variant == "primary" {
        "button-primary-disabled".to_string()
    } else {
        format!("button-{variant}")
    };
    let component_variant = if disabled { "disabled" } else { variant };
    let icon = icon.unwrap_or_else(|| {
        if variant == "icon" {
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
            aria_label: if aria_label.is_empty() { None } else { Some(aria_label) },
            "data-component-id": component_id,
            "data-component-type": "button",
            "data-component-variant": component_variant,
            onclick: move |event| { if let Some(onclick) = onclick { onclick.call(event); } },
            if variant == "icon" {
                span { class: "material-symbols-outlined text-title-md", aria_hidden: "true", "{icon}" }
            } else if variant == "with-icon" {
                span { class: "material-symbols-outlined text-title-md", aria_hidden: "true", "{icon}" }
                span { class: "font-label text-label-lg", "{label}" }
            } else {
                span { class: "font-label text-label-lg", "{label}" }
            }
        }
    }
}

pub(crate) fn button_variant_class(variant: &str, disabled: bool) -> &'static str {
    if disabled {
        return "inline-flex items-center justify-center gap-gutter-sm px-gutter-md py-gutter-sm rounded bg-light-surface-container-high text-light-on-surface-variant opacity-60 cursor-not-allowed";
    }
    match variant {
        "secondary" => "inline-flex items-center justify-center gap-gutter-sm px-gutter-md py-gutter-sm rounded bg-light-surface-container-lowest text-light-on-surface border border-light-outline-variant hover:bg-light-surface-container-low transition-colors duration-state-change ease-state-change focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary",
        "icon" => "inline-flex items-center justify-center w-9 h-9 rounded bg-light-surface-container-lowest text-light-on-surface border border-light-outline-variant hover:bg-light-surface-container-low transition-colors duration-state-change ease-state-change focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary",
        "with-icon" => "inline-flex items-center justify-center gap-gutter-sm px-gutter-md py-gutter-sm rounded bg-light-secondary text-light-on-secondary hover:opacity-95 transition-opacity duration-state-change ease-state-change focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-secondary",
        _ => "inline-flex items-center justify-center gap-gutter-sm px-gutter-md py-gutter-sm rounded bg-light-primary text-light-on-primary hover:bg-light-primary-container active:scale-[0.99] transition-colors duration-state-change ease-state-change focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-light-primary",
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
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let required = required.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|message| !message.is_empty());
    let component_id = if has_error {
        "input-field-error"
    } else if disabled {
        "input-field-disabled"
    } else if readonly {
        "input-field-readonly"
    } else if icon.is_some() {
        "input-field-icon"
    } else {
        "input-field-text"
    };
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
    rsx! { label { class: rendered_class, r#for: id.as_deref(), "data-component-id": component_id, "data-component-type": "input-field", "data-component-variant": if has_error { "error" } else if disabled { "disabled" } else if readonly { "readonly" } else { "text" },
        span { class: "field-label", "{label}" if required { span { class: "text-light-error", aria_hidden: "true", " *" } } }
        div { class: "input-field-control",
            if let Some(icon) = icon { span { class: "material-symbols-outlined input-field-icon", aria_hidden: "true", "{icon}" } }
            input { class: "field-input", id, r#type: input_type.unwrap_or_else(|| "text".to_string()), value: "{value}", placeholder, disabled, readonly, required, aria_invalid: has_error.to_string(), aria_describedby: describedby, oninput: move |evt| oninput.call(evt.value()) }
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
    required: Option<bool>,
    class: Option<String>,
    error: Option<String>,
    description: Option<String>,
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let component_id = if has_error {
        "select-native-error"
    } else if disabled.unwrap_or(false) {
        "select-native-disabled"
    } else {
        "select-native"
    };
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
    rsx! {
        label {
            class: rendered_class,
            r#for: id.as_deref(),
            "data-component-id": component_id,
            "data-component-type": "select",
            "data-component-variant": if has_error { "error" } else if disabled.unwrap_or(false) { "disabled" } else { "native" },
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            select {
                class: "field-input",
                id,
                value: "{value}",
                disabled: disabled.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                onchange: move |evt| onchange.call(evt.value()),
                {options.iter().map(|option| {
                    let selected = *option == value;
                    rsx! { option { value: "{option}", selected, "{option}" } }
                })}
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), role: "status", "{error}" }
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
) -> Element {
    let mut rendered_class = "stitch-checkbox".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    rsx! {
        label { class: rendered_class, r#for: id.as_deref(), "data-component-id": if checked { "checkbox-checked" } else { "checkbox-standard" }, "data-component-type": "checkbox", "data-component-variant": if checked { "checked" } else { "standard" },
            input { r#type: "checkbox", id, checked, disabled: disabled.unwrap_or(false), required: required.unwrap_or(false), onchange: move |evt| onchange.call(evt.checked()) }
            span { "{label}" }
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
) -> Element {
    let mut rendered_class = "stitch-radio".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    rsx! {
        label { class: rendered_class, r#for: id.as_deref(), "data-component-id": "radio-standard", "data-component-type": "radio",
            input { r#type: "radio", id, checked, name, disabled: disabled.unwrap_or(false), onchange: move |evt| onchange.call(evt.checked()) }
            span { "{label}" }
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
) -> Element {
    let mut rendered_class = "stitch-toggle".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let has_description = description.is_some();
    let component_id = if has_description {
        "toggle-with-description"
    } else if checked {
        "toggle-standard-on"
    } else {
        "toggle-standard"
    };
    rsx! {
        label { class: rendered_class, r#for: id.as_deref(), "data-component-id": component_id, "data-component-type": "toggle", "data-component-variant": if has_description { "description" } else if checked { "on" } else { "standard" },
            input { r#type: "checkbox", id, checked, disabled: disabled.unwrap_or(false), onchange: move |evt| onchange.call(evt.checked()) }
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
    let component_id = if has_error {
        "slider-error"
    } else if disabled.unwrap_or(false) {
        "slider-disabled"
    } else if ticks.as_ref().is_some_and(|ticks| !ticks.is_empty()) {
        "slider-discrete"
    } else {
        "slider-continuous"
    };
    let error_id = id.as_ref().map(|id| format!("{id}-error"));
    let description_id = id.as_ref().map(|id| format!("{id}-description"));
    let list_id = id.as_ref().map(|id| format!("{id}-ticks"));
    let ticks = ticks.unwrap_or_default();
    let has_ticks = !ticks.is_empty();
    let list = if has_ticks { list_id.as_deref() } else { None };
    let describedby = if has_error {
        error_id.as_deref()
    } else if description.as_ref().is_some_and(|text| !text.is_empty()) {
        description_id.as_deref()
    } else {
        None
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: id.as_deref(),
            "data-component-id": component_id,
            "data-component-type": "slider",
            "data-component-variant": if has_error { "error" } else if disabled.unwrap_or(false) { "disabled" } else if has_ticks { "discrete" } else { "continuous" },
            div { class: "slider-header",
                span { class: "field-label", "{label}" }
                if show_value.unwrap_or(false) { span { class: "slider-value", "{value}" } }
            }
            input {
                class: "slider-input",
                r#type: "range",
                id,
                value: "{value}",
                min: min.unwrap_or_else(|| "0".into()),
                max: max.unwrap_or_else(|| "100".into()),
                step: step.unwrap_or_else(|| "1".into()),
                disabled: disabled.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                list,
                oninput: move |evt| oninput.call(evt.value()),
            }
            if has_ticks {
                if let Some(list_id) = list_id.as_deref() {
                    datalist { id: list_id, {ticks.iter().map(|tick| rsx! { option { value: "{tick}" } })} }
                }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" }
            }
        }
    }
}

/// DatePicker 组件。
#[component]
pub fn DatePicker(
    label: String,
    value: String,
    onchange: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    required: Option<bool>,
    min: Option<String>,
    max: Option<String>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let mut rendered_class = "field stitch-date-picker".to_string();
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
    rsx! {
        label {
            class: rendered_class,
            r#for: id.as_deref(),
            "data-component-id": if has_error { "date-picker-error" } else if disabled.unwrap_or(false) { "date-picker-disabled" } else { "date-picker-default" },
            "data-component-type": "date-picker",
            "data-component-variant": if has_error { "error" } else if disabled.unwrap_or(false) { "disabled" } else { "default" },
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            input {
                class: "field-input",
                r#type: "date",
                id,
                value: "{value}",
                min,
                max,
                disabled: disabled.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                onchange: move |evt| onchange.call(evt.value()),
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" }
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
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let component_id = if has_error {
        "textarea-error"
    } else if disabled.unwrap_or(false) {
        "textarea-disabled"
    } else {
        "textarea-default"
    };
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
    let error_id = id.as_ref().map(|id| format!("{id}-error"));
    let description_id = id.as_ref().map(|id| format!("{id}-description"));
    let counter_id = id.as_ref().map(|id| format!("{id}-counter"));
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let show_counter = show_counter.unwrap_or(false);
    let char_count = value.chars().count();
    let counter_max = max_length.unwrap_or(200);
    let mut describedby_parts = Vec::new();
    if has_error {
        if let Some(error_id) = error_id.as_deref() {
            describedby_parts.push(error_id);
        }
    } else if has_description {
        if let Some(description_id) = description_id.as_deref() {
            describedby_parts.push(description_id);
        }
    }
    if show_counter {
        if let Some(counter_id) = counter_id.as_deref() {
            describedby_parts.push(counter_id);
        }
    }
    let describedby = if describedby_parts.is_empty() {
        None
    } else {
        Some(describedby_parts.join(" "))
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: id.as_deref(),
            "data-component-id": component_id,
            "data-component-type": "textarea",
            "data-component-variant": rendered_variant,
            div { class: "textarea-header",
                span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
                if show_counter { span { class: "textarea-counter field-description", id: counter_id.as_deref(), "{char_count} / {counter_max}" } }
            }
            textarea {
                class: "field-input",
                id,
                value: "{value}",
                placeholder: "{placeholder}",
                rows: rows.unwrap_or(4),
                maxlength: max_length,
                disabled: disabled.unwrap_or(false),
                readonly: readonly.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                oninput: move |evt| oninput.call(evt.value()),
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), role: "status", "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" }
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
) -> Element {
    let step = step.unwrap_or(1).max(1);
    let can_decrement = min.is_none_or(|min| value > min);
    let can_increment = max.is_none_or(|max| value < max);
    let decremented = apply_bounds(value.saturating_sub(step), min, max);
    let incremented = apply_bounds(value.saturating_add(step), min, max);
    rsx! {
        div {
            class: "stitch-number-input inline-flex items-center border border-light-outline-variant bg-light-surface-container-lowest rounded-md overflow-hidden",
            "data-component-id": "number-input-default",
            "data-component-type": "number-input",
            "data-component-variant": "default",
            button { class: "px-gutter-sm py-gutter-xs bg-light-surface-container-low text-light-on-surface border-r border-light-outline-variant disabled:opacity-50", r#type: "button", aria_label: "减少数值", disabled: !can_decrement, onclick: move |_| onchange.call(decremented),
                span { class: "material-symbols-outlined text-title-md", aria_hidden: "true", "remove" }
            }
            input {
                r#type: "number",
                aria_label: label,
                value: value.to_string(),
                min,
                max,
                step,
                class: "w-14 text-center bg-transparent border-0 py-1 font-code text-code-md text-light-on-surface tabular-nums",
                oninput: move |evt| { if let Ok(next) = evt.value().parse::<i64>() { onchange.call(apply_bounds(next, min, max)); } },
            }
            button { class: "px-gutter-sm py-gutter-xs bg-light-surface-container-low text-light-on-surface border-l border-light-outline-variant disabled:opacity-50", r#type: "button", aria_label: "增加数值", disabled: !can_increment, onclick: move |_| onchange.call(incremented),
                span { class: "material-symbols-outlined text-title-md", aria_hidden: "true", "add" }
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
) -> Element {
    let required = required.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|message| !message.is_empty());
    let class = if has_error {
        "stitch-form-field field form-field-error"
    } else {
        "stitch-form-field field"
    };
    rsx! {
        div { class, "data-component-id": "form-field-default", "data-component-type": "form-field", "data-component-variant": if has_error { "error" } else { "default" },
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
) -> Element {
    let query = value.to_lowercase();
    let visible_options = options
        .iter()
        .filter(|option| query.is_empty() || option.to_lowercase().contains(&query))
        .cloned()
        .collect::<Vec<_>>();
    let placeholder = placeholder.unwrap_or_else(|| "输入或选择…".to_string());
    let component_id = if value.is_empty() {
        "combobox-default"
    } else {
        "combobox-dark"
    };
    rsx! {
        div { class: "stitch-combobox", "data-component-id": component_id, "data-component-type": "combobox", "data-component-variant": if value.is_empty() { "default" } else { "filled" },
            input {
                r#type: "text",
                class: "field-input",
                role: "combobox",
                value: "{value}",
                placeholder,
                aria_expanded: open.to_string(),
                aria_haspopup: "listbox",
                aria_autocomplete: "list",
                oninput: move |evt| { oninput.call(evt.value()); ontoggle.call(true); },
                onfocus: move |_| ontoggle.call(true),
            }
            button { class: "stitch-combobox-toggle", r#type: "button", aria_label: if open { "收起选项" } else { "展开选项" }, onclick: move |_| ontoggle.call(!open),
                span { class: "material-symbols-outlined", aria_hidden: "true", if open { "expand_less" } else { "expand_more" } }
            }
            if open {
                ul { class: "stitch-dropdown-menu", role: "listbox",
                    if visible_options.is_empty() {
                        li { class: "kpi-note", "无匹配选项" }
                    } else {
                        {visible_options.iter().map(|option| {
                            let option_value = shared_str(option);
                            let selected = option.to_lowercase() == query;
                            rsx! {
                                li {
                                    button { r#type: "button", role: "option", aria_selected: selected.to_string(), onclick: move |_| { onchange.call(option_value.to_string()); ontoggle.call(false); }, "{option}" }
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
    onchange: EventHandler<String>,
) -> Element {
    let length = length.unwrap_or(6).clamp(1, 12);
    let disabled = disabled.unwrap_or(false);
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
    rsx! {
        div { class: "stitch-otp-input", "data-component-id": "otp-input-default", "data-component-type": "otp-input", "data-component-variant": "default",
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
                        aria_label: format!("验证码第 {} 位", index + 1),
                        inputmode: "numeric",
                        pattern: "[0-9]*",
                        maxlength: "1",
                        autocomplete: "one-time-code",
                        oninput: move |evt| { let next = replace_otp_character(&current, index, &evt.value()); onchange.call(next); },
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
pub fn PasswordStrength(value: String, min_length: Option<usize>) -> Element {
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
    rsx! {
        div { class: format!("stitch-password-strength password-strength-{level}"), "data-component-id": "password-strength-default", "data-component-type": "password-strength", "data-component-variant": level,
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
) -> Element {
    let placeholder = placeholder.unwrap_or_else(|| "输入标签按回车...".to_string());
    let can_add = !value.trim().is_empty();
    let keydown_value = shared_str(&value);
    let click_value = keydown_value.clone();
    rsx! {
        div { class: "stitch-tag-input", "data-component-id": "tag-input-default", "data-component-type": "tag-input", "data-component-variant": "default",
            div { class: "tag-list", id: "stitch-tags",
                {tags.iter().map(|tag| {
                    let tag = shared_str(tag);
                    let remove_tag = tag.clone();
                    rsx! { span { class: "stitch-tag", key: "{tag}", Badge { label: tag.to_string() } button { r#type: "button", aria_label: format!("移除标签 {tag}"), onclick: move |_| onremove.call(remove_tag.to_string()), "×" } } }
                })}
            }
            div { class: "tag-input-row",
                input {
                    class: "field-input",
                    value: "{value}",
                    placeholder,
                    aria_label: "添加标签",
                    oninput: move |evt| oninput.call(evt.value()),
                    onkeydown: move |evt| { if evt.key() == dioxus::html::Key::Enter { evt.prevent_default(); let tag = keydown_value.trim().to_string(); if !tag.is_empty() { onadd.call(tag); } } },
                }
                button { class: "btn-outline", r#type: "button", disabled: !can_add, onclick: move |_| { let tag = click_value.trim().to_string(); if !tag.is_empty() { onadd.call(tag); } }, "添加" }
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
) -> Element {
    let max = max.unwrap_or(5).clamp(1, 10);
    let value = value.clamp(0, max);
    let aria_label = aria_label.unwrap_or_else(|| "评分".to_string());
    rsx! {
        div { class: "stitch-rating", role: "radiogroup", aria_label, "data-component-id": "rating-default", "data-component-type": "rating", "data-component-variant": "default",
            {(1..=max).map(|n| {
                let selected = n <= value;
                let checked = n == value;
                rsx! { button { class: if selected { "rating-star selected" } else { "rating-star" }, r#type: "button", role: "radio", aria_checked: checked.to_string(), aria_label: format!("{n} / {max}"), onclick: move |_| onchange.call(n), if checked { "★" } else if selected { "★" } else { "☆" } } }
            })}
        }
    }
}

/// Calendar 组件。
#[component]
pub fn Calendar(
    value: String,
    month: Option<String>,
    onchange: EventHandler<String>,
    onmonthchange: Option<EventHandler<String>>,
) -> Element {
    let view_month = month
        .filter(|month| parse_month(month).is_some())
        .or_else(|| {
            value
                .get(0..7)
                .map(str::to_string)
                .filter(|month| parse_month(month).is_some())
        })
        .unwrap_or_else(|| "2026-12".to_string());
    let (year, month_number) = parse_month(&view_month).unwrap_or((2026, 12));
    let month_label = format!("{year:04}-{month_number:02}");
    let leading_blanks = weekday(year, month_number, 1);
    let days = days_in_month(year, month_number);
    let previous_month = shared_str(&shift_month(&month_label, -1));
    let next_month = shared_str(&shift_month(&month_label, 1));
    let weekdays = ["日", "一", "二", "三", "四", "五", "六"];
    rsx! {
        section { class: "stitch-calendar", aria_label: "日历", "data-component-id": "calendar-default", "data-component-type": "calendar", "data-component-variant": "default",
            header { class: "calendar-head",
                button { r#type: "button", aria_label: "上一个月", onclick: move |_| { if let Some(onmonthchange) = onmonthchange { onmonthchange.call(previous_month.to_string()); } }, "‹" }
                strong { "{month_label}" }
                button { r#type: "button", aria_label: "下一个月", onclick: move |_| { if let Some(onmonthchange) = onmonthchange { onmonthchange.call(next_month.to_string()); } }, "›" }
            }
            div { class: "calendar-grid calendar-weekdays", aria_hidden: "true", {weekdays.iter().map(|day| rsx! { span { "{day}" } })} }
            div { class: "calendar-grid",
                {(0..leading_blanks).map(|index| rsx! { span { class: "calendar-blank", key: "blank-{index}" } })}
                {(1..=days).map(|day| {
                    let day_value = format!("{year:04}-{month_number:02}-{day:02}");
                    let selected = value == day_value;
                    let event_day = shared_str(&day_value);
                    rsx! { button { class: if selected { "calendar-day selected" } else { "calendar-day" }, key: "{day}", r#type: "button", aria_pressed: selected.to_string(), aria_label: day_value.as_str(), onclick: move |_| onchange.call(event_day.to_string()), "{day}" } }
                })}
            }
        }
    }
}

pub(crate) fn parse_month(value: &str) -> Option<(i32, u32)> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    Some((year, month))
}

pub(crate) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

pub(crate) fn weekday(year: i32, month: u32, day: u32) -> usize {
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut year = year;
    if month < 3 {
        year -= 1;
    }
    let index = (month as usize).saturating_sub(1).min(11);
    let result =
        (year + year / 4 - year / 100 + year / 400 + OFFSETS[index] + day as i32).rem_euclid(7);
    result as usize
}

pub(crate) fn shift_month(month: &str, delta: i32) -> String {
    let (year, month) = parse_month(month).unwrap_or((2026, 12));
    let zero_based = year * 12 + month as i32 - 1 + delta;
    let shifted_year = zero_based.div_euclid(12);
    let shifted_month = zero_based.rem_euclid(12) + 1;
    format!("{shifted_year:04}-{shifted_month:02}")
}

/// DateRangePicker 组件。
#[component]
pub fn DateRangePicker(
    start: String,
    end: String,
    onstart: EventHandler<String>,
    onend: EventHandler<String>,
    label_start: Option<String>,
    label_end: Option<String>,
) -> Element {
    let label_start = label_start.unwrap_or_else(|| "开始日期".to_string());
    let label_end = label_end.unwrap_or_else(|| "结束日期".to_string());
    let start_max = if end.is_empty() {
        None
    } else {
        Some(end.as_str())
    };
    let end_min = if start.is_empty() {
        None
    } else {
        Some(start.as_str())
    };
    rsx! {
        div { class: "stitch-date-range-picker", "data-component-id": "date-range-picker-default", "data-component-type": "date-range-picker", "data-component-variant": "default",
            label { class: "field", span { class: "field-label", "{label_start}" } input { class: "field-input", r#type: "date", value: "{start}", max: start_max, oninput: move |evt| onstart.call(evt.value()) } }
            label { class: "field", span { class: "field-label", "{label_end}" } input { class: "field-input", r#type: "date", value: "{end}", min: end_min, oninput: move |evt| onend.call(evt.value()) } }
        }
    }
}

/// TimePicker 组件。
#[component]
pub fn TimePicker(label: String, value: String, onchange: EventHandler<String>) -> Element {
    rsx! {
        label { class: "field stitch-time-picker", "data-component-id": "time-picker-default", "data-component-type": "time-picker", "data-component-variant": "default",
            span { class: "field-label", "{label}" }
            input { class: "field-input", r#type: "time", value: "{value}", oninput: move |evt| onchange.call(evt.value()) }
        }
    }
}

/// StepperInput 组件。
#[component]
pub fn StepperInput(
    label: String,
    value: i64,
    min: Option<i64>,
    max: Option<i64>,
    step: Option<i64>,
    onchange: EventHandler<i64>,
) -> Element {
    rsx! {
        div { class: "stitch-stepper-input", "data-component-id": "stepper-input-default", "data-component-type": "stepper-input", "data-component-variant": "default",
            NumberInput { label, value, min, max, step, onchange }
        }
    }
}

/// CreditCardInput 组件。
#[component]
pub fn CreditCardInput(label: String, value: String, onchange: EventHandler<String>) -> Element {
    let brand = credit_card_brand(&value);
    rsx! { label { class: "field stitch-credit-card-input", "data-component-id": "credit-card-input-default", "data-component-type": "credit-card-input", "data-component-variant": brand.to_lowercase(), span { class: "field-label", "{label}" } div { class: "credit-card-input-wrap", input { class: "field-input", r#type: "text", value: "{value}", placeholder: "4242 4242 4242 4242", inputmode: "numeric", autocomplete: "cc-number", oninput: move |evt| onchange.call(evt.value()) } span { class: "badge", "{brand}" } } } }
}

pub(crate) fn credit_card_brand(value: &str) -> &'static str {
    let digits = value
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    if digits.starts_with('4') {
        "Visa"
    } else if digits.starts_with('3') && digits.chars().nth(1).is_some_and(|c| c == '4' || c == '7')
    {
        "Amex"
    } else if digits.starts_with('5') {
        "Mastercard"
    } else if digits.starts_with('6') {
        "Discover"
    } else {
        "Card"
    }
}

/// CronPicker 组件。
#[component]
pub fn CronPicker(
    value: String,
    onchange: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "Cron 表达式".to_string());
    let presets = [
        "* * * * *",
        "0 * * * *",
        "0 9 * * *",
        "0 9 * * 1-5",
        "0 0 * * *",
        "0 0 1 * *",
    ];
    rsx! { section { class: "stitch-cron-picker", "data-component-id": "cron-picker-default", "data-component-type": "cron-picker", "data-component-variant": "default", span { class: "field-label", "{aria_label}" } input { class: "field-input mono", value: "{value}", aria_label, placeholder: "* * * * *", oninput: move |evt| onchange.call(evt.value()) } div { class: "cron-presets", {presets.iter().map(|preset| { let value = shared_str(preset); rsx! { button { class: if value.as_ref() == *preset { "active" } else { "" }, r#type: "button", onclick: move |_| onchange.call(value.to_string()), "{preset}" } } })} } } }
}

/// EnvEditor 组件。
#[component]
pub fn EnvEditor(
    items: Vec<(String, String)>,
    onchange: EventHandler<Vec<(String, String)>>,
) -> Element {
    // 每行三个 handler 都需要整表快照：共享一份 `Rc<[(String,String)]>`，
    // 点击时才 `to_vec()` 物化（每行由 3 份深拷贝降为 1 份引用计数）。
    let shared_items: std::rc::Rc<[(String, String)]> = items.into_boxed_slice().into();
    let add_items = shared_items.clone();
    rsx! { section { class: "stitch-env-editor", aria_label: "环境变量", "data-component-id": "env-editor-default", "data-component-type": "env-editor", "data-component-variant": "default",
        {shared_items.iter().enumerate().map(|(index, (key, value))| { let items_for_key = shared_items.clone(); let items_for_value = shared_items.clone(); let items_for_remove = shared_items.clone(); rsx! { div { class: "env-editor-row", key: "{index}",
            input { class: "field-input mono", value: key, placeholder: "KEY", aria_label: "环境变量名", oninput: move |evt| { let mut next = items_for_key.to_vec(); next[index].0 = evt.value(); onchange.call(next); } }
            input { class: "field-input mono", value: value, placeholder: "value", aria_label: "环境变量值", oninput: move |evt| { let mut next = items_for_value.to_vec(); next[index].1 = evt.value(); onchange.call(next); } }
            button { r#type: "button", aria_label: "删除环境变量", onclick: move |_| { let mut next = items_for_remove.to_vec(); if index < next.len() { next.remove(index); } onchange.call(next); }, "×" }
        } } })}
        button { class: "btn-outline", r#type: "button", onclick: move |_| { let mut next = add_items.to_vec(); next.push((String::new(), String::new())); onchange.call(next); }, "添加变量" }
    } }
}

/// ColorPicker 组件。
#[component]
pub fn ColorPicker(label: String, value: String, onchange: EventHandler<String>) -> Element {
    rsx! { label { class: "field stitch-color-picker", "data-component-id": "color-picker-default", "data-component-type": "color-picker", "data-component-variant": "default", span { class: "field-label", "{label}" } input { class: "color-picker-input", r#type: "color", value: "{value}", oninput: move |evt| onchange.call(evt.value()) } } }
}

/// RichTextEditor 组件。
#[component]
pub fn RichTextEditor(
    value: String,
    onchange: EventHandler<String>,
    placeholder: Option<String>,
) -> Element {
    let placeholder = placeholder.unwrap_or_else(|| "输入富文本…".to_string());
    let shared = shared_str(&value);
    let value_for_bold = shared.clone();
    let value_for_italic = shared.clone();
    let value_for_list = shared;
    rsx! { section { class: "stitch-rich-text-editor", "data-component-id": "rich-text-editor-default", "data-component-type": "rich-text-editor", "data-component-variant": "default", div { class: "rich-text-toolbar", role: "toolbar", aria_label: "格式化",
        button { r#type: "button", aria_label: "加粗", onclick: move |_| { let next = if value_for_bold.is_empty() { "**粗体**".to_string() } else { format!("{value_for_bold}**粗体**") }; onchange.call(next); }, "B" }
        button { r#type: "button", aria_label: "斜体", onclick: move |_| { let next = if value_for_italic.is_empty() { "_斜体_".to_string() } else { format!("{value_for_italic}_斜体_") }; onchange.call(next); }, "I" }
        button { r#type: "button", aria_label: "列表", onclick: move |_| { let next = if value_for_list.is_empty() { "\n- 列表项".to_string() } else { format!("{value_for_list}\n- 列表项") }; onchange.call(next); }, "List" }
    } textarea { class: "field-input rich-text-area", value: "{value}", placeholder, oninput: move |evt| onchange.call(evt.value()) } } }
}

/// PromptInput 组件。
#[component]
pub fn PromptInput(
    value: String,
    placeholder: Option<String>,
    pending: bool,
    oninput: EventHandler<String>,
    onsubmit: EventHandler<String>,
) -> Element {
    let placeholder = placeholder.unwrap_or_else(|| "输入指令…".to_string());
    let can_submit = !value.trim().is_empty() && !pending;
    let submit_value = shared_str(&value);
    rsx! {
        form { class: "stitch-prompt-input", aria_label: "提示输入", "data-component-id": "prompt-input-default", "data-component-type": "prompt-input", "data-component-variant": "default",
            onsubmit: move |evt| { evt.prevent_default(); if can_submit { onsubmit.call(submit_value.to_string()); } },
            textarea { class: "field-input", value: "{value}", placeholder, disabled: pending, aria_label: "提示", oninput: move |evt| oninput.call(evt.value()) }
            button { class: "btn-primary", r#type: "submit", disabled: !can_submit, aria_busy: pending.to_string(), if pending { "运行中…" } else { "发送" } }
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
) -> Element {
    let show_clear = !value.is_empty() && onclear.is_some();
    let data_variant = if value.is_empty() {
        "default"
    } else {
        "filled"
    };
    let component_id = if value.is_empty() {
        "search-bar-default"
    } else {
        "search-bar-filled"
    };
    rsx! {
        div {
            class: "stitch-search-bar w-80 max-w-full flex items-center gap-2 px-3 py-2 rounded-lg bg-light-surface-container-lowest border border-light-outline-variant focus-within:border-light-primary focus-within:ring-2 focus-within:ring-light-primary",
            role: "search",
            "data-component-id": component_id,
            "data-component-type": "search-bar",
            "data-component-variant": data_variant,
            span { class: "material-symbols-outlined text-light-on-surface-variant text-lg", aria_hidden: "true", "search" }
            input {
                r#type: "search",
                aria_label: "搜索",
                placeholder,
                value: "{value}",
                class: "flex-1 min-w-0 bg-transparent border-0 p-0 font-body text-body-md text-light-on-surface focus:ring-0",
                oninput: move |evt| oninput.call(evt.value()),
            }
            kbd { class: "hidden sm:inline px-1.5 py-0.5 rounded bg-light-surface-container-low border border-light-outline-variant font-code text-code-sm text-light-on-surface-variant", "⌘K" }
            if show_clear {
                button { class: "inline-flex items-center justify-center w-6 h-6 rounded-full bg-light-surface-container text-light-on-surface-variant", r#type: "button", aria_label: "清空搜索", onclick: move |evt| { if let Some(onclear) = onclear { onclear.call(evt); } },
                    span { class: "material-symbols-outlined text-sm", aria_hidden: "true", "close" }
                }
            }
        }
    }
}

/// FileUpload 组件。
#[component]
pub fn FileUpload(
    label: String,
    accept: Option<String>,
    multiple: Option<bool>,
    onchange: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    required: Option<bool>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    variant: Option<String>,
    prompt: Option<String>,
    hint: Option<String>,
    icon: Option<String>,
) -> Element {
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let rendered_variant = variant.unwrap_or_else(|| "default".to_string());
    let is_dropzone = rendered_variant == "dropzone";
    let mut rendered_class = "stitch-file-upload field".to_string();
    if is_dropzone {
        rendered_class.push_str(" stitch-file-upload-dropzone");
    }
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
    let component_id = if has_error {
        "file-upload-error"
    } else if disabled.unwrap_or(false) {
        "file-upload-disabled"
    } else if is_dropzone {
        "file-upload-dropzone"
    } else {
        "file-upload-default"
    };
    let component_variant = if has_error {
        "error".to_string()
    } else if disabled.unwrap_or(false) {
        "disabled".to_string()
    } else {
        rendered_variant
    };
    let prompt = prompt.unwrap_or_else(|| "点击选择或拖拽文件到此处".to_string());
    let icon = icon.unwrap_or_else(|| "cloud_upload".to_string());
    let hint = hint.filter(|text| !text.is_empty());
    rsx! {
        label {
            class: rendered_class,
            r#for: id.as_deref(),
            "data-component-id": component_id,
            "data-component-type": "file-upload",
            "data-component-variant": component_variant,
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            input {
                class: if is_dropzone { "file-upload-input" } else { "field-input" },
                r#type: "file",
                id,
                accept: accept.unwrap_or_default(),
                multiple: multiple.unwrap_or(false),
                disabled: disabled.unwrap_or(false),
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                onchange: move |evt| onchange.call(evt.value()),
            }
            if is_dropzone {
                span { class: "file-upload-dropzone-body",
                    span { class: "material-symbols-outlined file-upload-dropzone-icon", aria_hidden: "true", "{icon}" }
                    span { class: "file-upload-dropzone-prompt", "{prompt}" }
                    if let Some(hint) = hint { span { class: "file-upload-dropzone-hint", "{hint}" } }
                }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_deref(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_deref(), "{description}" }
            }
        }
    }
}

/// CascadeSelect 组件。
#[component]
pub fn CascadeSelect(
    options: Vec<(String, Vec<String>)>,
    value_primary: String,
    value_secondary: String,
    onchange_primary: EventHandler<String>,
    onchange_secondary: EventHandler<String>,
) -> Element {
    let secondary_options = options
        .iter()
        .find(|(name, _)| *name == value_primary)
        .map(|(_, children)| children.as_slice())
        .unwrap_or(&[]);
    rsx! { section { class: "stitch-cascade-select", "data-component-id": "cascade-select-default", "data-component-type": "cascade-select", "data-component-variant": "default",
        label { class: "field", span { class: "field-label", "一级" } select { class: "field-input", value: "{value_primary}", onchange: move |evt| { onchange_primary.call(evt.value()); onchange_secondary.call(String::new()); }, {options.iter().map(|(name, _)| rsx! { option { value: name, "{name}" } })} } }
        label { class: "field", span { class: "field-label", "二级" } select { class: "field-input", value: "{value_secondary}", onchange: move |evt| onchange_secondary.call(evt.value()), option { value: "", "请选择" } {secondary_options.iter().map(|name| rsx! { option { value: name, "{name}" } })} } }
    } }
}

/// AddressPicker 组件。
#[component]
pub fn AddressPicker(
    value: String,
    regions: Vec<String>,
    onchange: EventHandler<String>,
    label: Option<String>,
) -> Element {
    let label = label.unwrap_or_else(|| "地址".to_string());
    rsx! { section { class: "stitch-address-picker", "data-component-id": "address-picker-default", "data-component-type": "address-picker", "data-component-variant": "default", span { class: "field-label", "{label}" } input { class: "field-input", value: "{value}", placeholder: "详细地址", oninput: move |evt| onchange.call(evt.value()) } if !regions.is_empty() { div { class: "address-picker-regions", {regions.iter().map(|region| { let value = shared_str(region); rsx! { button { r#type: "button", onclick: move |_| onchange.call(value.to_string()), "{region}" } } })} } } } }
}

/// Mention 组件。
#[component]
pub fn Mention(
    value: String,
    suggestions: Vec<String>,
    open: bool,
    oninput: EventHandler<String>,
    onchoose: EventHandler<String>,
    ontoggle: EventHandler<bool>,
) -> Element {
    let query = value
        .rfind('@')
        .map(|index| value[index + 1..].to_lowercase())
        .unwrap_or_default();
    let visible = suggestions
        .iter()
        .filter(|item| query.is_empty() || item.to_lowercase().contains(&query))
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    rsx! { div { class: "stitch-mention", "data-component-id": "mention-default", "data-component-type": "mention", "data-component-variant": "default", input { class: "field-input", value: "{value}", placeholder: "输入 @ 提及…", oninput: move |evt| { let value = evt.value(); let mentioned = value.contains('@'); oninput.call(value); ontoggle.call(mentioned); } } if open { ul { class: "stitch-dropdown-menu", role: "listbox", if visible.is_empty() { li { class: "kpi-note", "无匹配" } } else { {visible.iter().map(|item| { let name = shared_str(item); rsx! { li { button { r#type: "button", role: "option", onclick: move |_| { onchoose.call(name.to_string()); ontoggle.call(false); }, "@{item}" } } } })} } } } } }
}

/// Avatar 组件。
#[component]
pub fn Avatar(label: String, initials: Option<String>) -> Element {
    let text = initials.unwrap_or_else(|| label.chars().take(2).collect());
    rsx! { span { class: "stitch-avatar", aria_label: label, "{text}" } }
}

/// AvatarGroup 组件。
#[component]
pub fn AvatarGroup(names: Vec<String>, max: Option<usize>) -> Element {
    let max = max.unwrap_or(4).max(1);
    let shown = names.iter().take(max).collect::<Vec<_>>();
    let extra = names.len().saturating_sub(shown.len());
    rsx! {
        div { class: "stitch-avatar-group", role: "group", aria_label: "参与者", "data-component-id": "avatar-group-default", "data-component-type": "avatar-group", "data-component-variant": "default",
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
pub fn Kbd(keys: Vec<String>, separator: Option<String>, aria_label: Option<String>) -> Element {
    let separator = separator.unwrap_or_else(|| "+".to_string());
    let aria_label = aria_label.unwrap_or_else(|| keys.join(&separator));
    rsx! {
        kbd { class: "stitch-kbd", aria_label, "data-component-id": "kbd-combo", "data-component-type": "kbd", "data-component-variant": "default",
            {keys.iter().enumerate().map(|(index, key)| rsx! {
                span { key: "{index}",
                    if index > 0 { span { class: "kbd-separator", aria_hidden: "true", "{separator}" } }
                    kbd { class: "kbd kbd-xs", "{key}" }
                }
            })}
        }
    }
}
