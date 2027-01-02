//! Stitch 原语 — 日期/时间与高级复合输入域（自 `form` 拆出，状态由调用方持有）。

use super::form::{input_event_blocked, next_field_id, toggle_event_blocked, NumberInput};
use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;

/// DatePicker 组件。
#[component]
pub fn DatePicker(
    label: String,
    value: String,
    onchange: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    required: Option<bool>,
    min: Option<String>,
    max: Option<String>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let mut rendered_class = "field stitch-date-picker".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled {
        rendered_class.push_str(" form-field-disabled");
    }
    if readonly {
        rendered_class.push_str(" form-field-readonly");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let field_id = id.unwrap_or_else(|| next_field_id("date-picker"));
    let error_id = format!("{field_id}-error");
    let description_id = format!("{field_id}-description");
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let describedby = if has_error {
        Some(error_id.as_str())
    } else if has_description {
        Some(description_id.as_str())
    } else {
        None
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "date-picker-error".to_string()
        } else if disabled {
            "date-picker-disabled".to_string()
        } else if readonly {
            "date-picker-readonly".to_string()
        } else {
            "date-picker-default".to_string()
        }
    });
    let variant = if has_error {
        "error"
    } else if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "date-picker",
            "data-component-variant": variant,
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            input {
                class: "field-input",
                r#type: "date",
                id: field_id,
                value: "{value}",
                min,
                max,
                disabled,
                readonly,
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                onchange: move |evt| { if input_event_blocked(disabled, readonly) { return; } onchange.call(evt.value()) },
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_str(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_str(), "{description}" }
            }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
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
    let resolved_component_id = component_id.unwrap_or_else(|| "calendar-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-calendar", aria_label: "日历", "data-component-id": resolved_component_id, "data-component-type": "calendar", "data-component-variant": variant,
            header { class: "calendar-head",
                button {
                    r#type: "button",
                    aria_label: "上一个月",
                    disabled,
                    onclick: move |_| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        if let Some(onmonthchange) = onmonthchange {
                            onmonthchange.call(previous_month.to_string());
                        }
                    },
                    "‹"
                }
                strong { "{month_label}" }
                button {
                    r#type: "button",
                    aria_label: "下一个月",
                    disabled,
                    onclick: move |_| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        if let Some(onmonthchange) = onmonthchange {
                            onmonthchange.call(next_month.to_string());
                        }
                    },
                    "›"
                }
            }
            div { class: "calendar-grid calendar-weekdays", aria_hidden: "true", {weekdays.iter().map(|day| rsx! { span { "{day}" } })} }
            div { class: "calendar-grid",
                {(0..leading_blanks).map(|index| rsx! { span { class: "calendar-blank", key: "blank-{index}" } })}
                {(1..=days).map(|day| {
                    let day_value = format!("{year:04}-{month_number:02}-{day:02}");
                    let selected = value == day_value;
                    let event_day = shared_str(&day_value);
                    rsx! {
                        button {
                            class: if selected { "calendar-day selected" } else { "calendar-day" },
                            key: "{day}",
                            r#type: "button",
                            aria_pressed: selected.to_string(),
                            aria_label: day_value.as_str(),
                            disabled,
                            onclick: move |_| {
                                if input_event_blocked(disabled, readonly) {
                                    return;
                                }
                                onchange.call(event_day.to_string());
                            },
                            "{day}"
                        }
                    }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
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
    let resolved_component_id =
        component_id.unwrap_or_else(|| "date-range-picker-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-date-range-picker", "data-component-id": resolved_component_id, "data-component-type": "date-range-picker", "data-component-variant": variant,
            label { class: "field", span { class: "field-label", "{label_start}" } input { class: "field-input", r#type: "date", value: "{start}", max: start_max, disabled, readonly, oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } onstart.call(evt.value()) } } }
            label { class: "field", span { class: "field-label", "{label_end}" } input { class: "field-input", r#type: "date", value: "{end}", min: end_min, disabled, readonly, oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } onend.call(evt.value()) } } }
        }
    }
}

/// TimePicker 组件。
#[component]
pub fn TimePicker(
    label: String,
    value: String,
    onchange: EventHandler<String>,
    id: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    required: Option<bool>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let has_error = error.as_ref().is_some_and(|text| !text.is_empty());
    let mut rendered_class = "field stitch-time-picker".to_string();
    if has_error {
        rendered_class.push_str(" form-field-error");
    }
    if disabled {
        rendered_class.push_str(" form-field-disabled");
    }
    if readonly {
        rendered_class.push_str(" form-field-readonly");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let field_id = id.unwrap_or_else(|| next_field_id("time-picker"));
    let error_id = format!("{field_id}-error");
    let description_id = format!("{field_id}-description");
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let describedby = if has_error {
        Some(error_id.as_str())
    } else if has_description {
        Some(description_id.as_str())
    } else {
        None
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "time-picker-error".to_string()
        } else if disabled {
            "time-picker-disabled".to_string()
        } else if readonly {
            "time-picker-readonly".to_string()
        } else {
            "time-picker-default".to_string()
        }
    });
    let variant = if has_error {
        "error"
    } else if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "time-picker",
            "data-component-variant": variant,
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            input {
                class: "field-input",
                r#type: "time",
                id: field_id,
                value: "{value}",
                disabled,
                readonly,
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } onchange.call(evt.value()) },
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_str(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_str(), "{description}" }
            }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "stepper-input-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-stepper-input", "data-component-id": resolved_component_id, "data-component-type": "stepper-input", "data-component-variant": variant,
            NumberInput { label, value, min, max, step, onchange, disabled: Some(disabled), readonly: Some(readonly) }
        }
    }
}

/// CreditCardInput 组件。
#[component]
pub fn CreditCardInput(
    label: String,
    value: String,
    onchange: EventHandler<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let brand = credit_card_brand(&value);
    let resolved_component_id =
        component_id.unwrap_or_else(|| "credit-card-input-default".to_string());
    let field_id = next_field_id("credit-card-input");
    let variant = if disabled {
        "disabled".to_string()
    } else if readonly {
        "readonly".to_string()
    } else {
        brand.to_lowercase()
    };
    rsx! { label { class: "field stitch-credit-card-input", r#for: field_id.as_str(), "data-component-id": resolved_component_id, "data-component-type": "credit-card-input", "data-component-variant": variant, span { class: "field-label", "{label}" } div { class: "credit-card-input-wrap", input { class: "field-input", id: field_id.as_str(), r#type: "text", value: "{value}", placeholder: "4242 4242 4242 4242", inputmode: "numeric", autocomplete: "cc-number", disabled, readonly, oninput: move |evt| { if input_event_blocked(disabled, readonly) { return; } onchange.call(evt.value()) } } span { class: "badge", "{brand}" } } } }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let label_text = aria_label.unwrap_or_else(|| "Cron 表达式".to_string());
    let presets = [
        "* * * * *",
        "0 * * * *",
        "0 9 * * *",
        "0 9 * * 1-5",
        "0 0 * * *",
        "0 0 1 * *",
    ];
    let resolved_component_id = component_id.unwrap_or_else(|| "cron-picker-default".to_string());
    let field_id = next_field_id("cron-picker");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-cron-picker", "data-component-id": resolved_component_id, "data-component-type": "cron-picker", "data-component-variant": variant,
            label { class: "field-label", r#for: field_id.as_str(), "{label_text.as_str()}" }
            input {
                class: "field-input mono",
                id: field_id,
                value: "{value}",
                aria_label: label_text.as_str(),
                placeholder: "* * * * *",
                disabled,
                readonly,
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    onchange.call(evt.value());
                }
            }
            div { class: "cron-presets",
                {presets.iter().map(|preset| {
                    let preset_value = shared_str(preset);
                    rsx! {
                        button {
                            class: if preset_value.as_ref() == *preset { "active" } else { "" },
                            r#type: "button",
                            disabled,
                            onclick: move |_| {
                                if input_event_blocked(disabled, readonly) {
                                    return;
                                }
                                onchange.call(preset_value.to_string());
                            },
                            "{preset}"
                        }
                    }
                })}
            }
        }
    }
}

/// EnvEditor 组件。
#[component]
pub fn EnvEditor(
    items: Vec<(String, String)>,
    onchange: EventHandler<Vec<(String, String)>>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    // 每行三个 handler 都需要整表快照：共享一份 `Rc<[(String,String)]>`，
    // 点击时才 `to_vec()` 物化（每行由 3 份深拷贝降为 1 份引用计数）。
    let shared_items: std::rc::Rc<[(String, String)]> = items.into_boxed_slice().into();
    let rows = rsx! {
        {shared_items.iter().enumerate().map(|(index, (key, value))| {
            let row_num = index + 1;
            let row_label = format!("环境变量 {row_num}");
            let items_for_key = shared_items.clone();
            let items_for_value = shared_items.clone();
            let items_for_remove = shared_items.clone();
            rsx! {
                div { class: "env-editor-row", key: "{index}", role: "group", aria_label: row_label,
                    input {
                        class: "field-input mono",
                        value: key,
                        placeholder: "KEY",
                        aria_label: "环境变量名",
                        disabled,
                        readonly,
                        oninput: move |evt| {
                            if input_event_blocked(disabled, readonly) {
                                return;
                            }
                            let mut next = items_for_key.to_vec();
                            next[index].0 = evt.value();
                            onchange.call(next);
                        }
                    }
                    input {
                        class: "field-input mono",
                        value: value,
                        placeholder: "value",
                        aria_label: "环境变量值",
                        disabled,
                        readonly,
                        oninput: move |evt| {
                            if input_event_blocked(disabled, readonly) {
                                return;
                            }
                            let mut next = items_for_value.to_vec();
                            next[index].1 = evt.value();
                            onchange.call(next);
                        }
                    }
                    button {
                        r#type: "button",
                        aria_label: "删除环境变量",
                        disabled,
                        onclick: move |_| {
                            if input_event_blocked(disabled, readonly) {
                                return;
                            }
                            let mut next = items_for_remove.to_vec();
                            if index < next.len() {
                                next.remove(index);
                            }
                            onchange.call(next);
                        },
                        "×"
                    }
                }
            }
        })}
    };
    let resolved_component_id = component_id.unwrap_or_else(|| "env-editor-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-env-editor", aria_label: "环境变量", "data-component-id": resolved_component_id, "data-component-type": "env-editor", "data-component-variant": variant,
            {rows}
            button {
                class: "btn-outline",
                r#type: "button",
                disabled,
                onclick: move |_| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    let mut next = shared_items.to_vec();
                    next.push((String::new(), String::new()));
                    onchange.call(next);
                },
                "添加变量"
            }
        }
    }
}

/// ColorPicker 组件。
#[component]
pub fn ColorPicker(
    label: String,
    value: String,
    onchange: EventHandler<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "color-picker-default".to_string());
    let field_id = next_field_id("color-picker");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        label { class: "field stitch-color-picker", r#for: field_id.as_str(), "data-component-id": resolved_component_id, "data-component-type": "color-picker", "data-component-variant": variant,
            span { class: "field-label", "{label}" }
            input {
                class: "color-picker-input",
                id: field_id.as_str(),
                r#type: "color",
                value: "{value}",
                disabled,
                readonly,
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    onchange.call(evt.value());
                }
            }
        }
    }
}

/// RichTextEditor 组件。
#[component]
pub fn RichTextEditor(
    value: String,
    onchange: EventHandler<String>,
    placeholder: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let placeholder = placeholder.unwrap_or_else(|| "输入富文本…".to_string());
    let shared = shared_str(&value);
    let value_for_bold = shared.clone();
    let value_for_italic = shared.clone();
    let value_for_list = shared;
    let resolved_component_id =
        component_id.unwrap_or_else(|| "rich-text-editor-default".to_string());
    let field_id = next_field_id("rich-text-editor");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-rich-text-editor", "data-component-id": resolved_component_id, "data-component-type": "rich-text-editor", "data-component-variant": variant,
            div { class: "rich-text-toolbar", role: "toolbar", aria_label: "格式化",
                button {
                    r#type: "button",
                    aria_label: "加粗",
                    disabled,
                    onclick: move |_| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        let next = if value_for_bold.is_empty() {
                            "**粗体**".to_string()
                        } else {
                            format!("{value_for_bold}**粗体**")
                        };
                        onchange.call(next);
                    },
                    "B"
                }
                button {
                    r#type: "button",
                    aria_label: "斜体",
                    disabled,
                    onclick: move |_| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        let next = if value_for_italic.is_empty() {
                            "_斜体_".to_string()
                        } else {
                            format!("{value_for_italic}_斜体_")
                        };
                        onchange.call(next);
                    },
                    "I"
                }
                button {
                    r#type: "button",
                    aria_label: "列表",
                    disabled,
                    onclick: move |_| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        let next = if value_for_list.is_empty() {
                            "\n- 列表项".to_string()
                        } else {
                            format!("{value_for_list}\n- 列表项")
                        };
                        onchange.call(next);
                    },
                    "List"
                }
            }
            textarea {
                class: "field-input rich-text-area",
                id: field_id,
                value: "{value}",
                placeholder,
                aria_label: "富文本内容",
                disabled,
                readonly,
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    onchange.call(evt.value());
                }
            }
        }
    }
}

/// PromptInput 组件。
#[component]
pub fn PromptInput(
    value: String,
    placeholder: Option<String>,
    pending: bool,
    oninput: EventHandler<String>,
    onsubmit: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let placeholder = placeholder.unwrap_or_else(|| "输入指令…".to_string());
    let blocked = pending || disabled;
    let can_submit = !value.trim().is_empty() && !blocked;
    let submit_value = shared_str(&value);
    let resolved_component_id = component_id.unwrap_or_else(|| "prompt-input-default".to_string());
    let field_id = next_field_id("prompt-input");
    let variant = if disabled {
        "disabled"
    } else if pending {
        "pending"
    } else {
        "default"
    };
    rsx! {
        form { class: "stitch-prompt-input", aria_label: "提示输入", "data-component-id": resolved_component_id, "data-component-type": "prompt-input", "data-component-variant": variant,
            onsubmit: move |evt| { evt.prevent_default(); if can_submit { onsubmit.call(submit_value.to_string()); } },
            textarea { class: "field-input", id: field_id, value: "{value}", placeholder, disabled: blocked, aria_label: "提示", oninput: move |evt| { if toggle_event_blocked(blocked) { return; } oninput.call(evt.value()) } }
            button { class: "btn-primary", r#type: "submit", disabled: !can_submit, aria_busy: pending.to_string(), if pending { "运行中…" } else { "发送" } }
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
    readonly: Option<bool>,
    required: Option<bool>,
    error: Option<String>,
    description: Option<String>,
    class: Option<String>,
    variant: Option<String>,
    prompt: Option<String>,
    hint: Option<String>,
    icon: Option<String>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let blocked = disabled || readonly;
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
    if disabled {
        rendered_class.push_str(" form-field-disabled");
    }
    if readonly {
        rendered_class.push_str(" form-field-readonly");
    }
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let field_id = id.unwrap_or_else(|| next_field_id("file-upload"));
    let error_id = format!("{field_id}-error");
    let description_id = format!("{field_id}-description");
    let has_description = description.as_ref().is_some_and(|text| !text.is_empty());
    let describedby = if has_error {
        Some(error_id.as_str())
    } else if has_description {
        Some(description_id.as_str())
    } else {
        None
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if has_error {
            "file-upload-error".to_string()
        } else if disabled {
            "file-upload-disabled".to_string()
        } else if readonly {
            "file-upload-readonly".to_string()
        } else if is_dropzone {
            "file-upload-dropzone".to_string()
        } else {
            "file-upload-default".to_string()
        }
    });
    let component_variant = if has_error {
        "error".to_string()
    } else if disabled {
        "disabled".to_string()
    } else if readonly {
        "readonly".to_string()
    } else {
        rendered_variant
    };
    let prompt = prompt.unwrap_or_else(|| "点击选择或拖拽文件到此处".to_string());
    let icon = icon.unwrap_or_else(|| "cloud_upload".to_string());
    let hint = hint.filter(|text| !text.is_empty());
    rsx! {
        label {
            class: rendered_class,
            "data-component-id": resolved_component_id,
            "data-component-type": "file-upload",
            "data-component-variant": component_variant,
            span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
            input {
                class: if is_dropzone { "file-upload-input" } else { "field-input" },
                r#type: "file",
                id: field_id,
                accept: accept.unwrap_or_default(),
                multiple: multiple.unwrap_or(false),
                disabled: blocked,
                required: required.unwrap_or(false),
                aria_invalid: has_error.to_string(),
                aria_describedby: describedby,
                onchange: move |evt| { if input_event_blocked(disabled, readonly) { return; } onchange.call(evt.value()) },
            }
            if is_dropzone {
                span { class: "file-upload-dropzone-body",
                    {Icon(&icon, "material-symbols-outlined file-upload-dropzone-icon")}
                    span { class: "file-upload-dropzone-prompt", "{prompt}" }
                    if let Some(hint) = hint { span { class: "file-upload-dropzone-hint", "{hint}" } }
                }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id.as_str(), "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.as_str(), "{description}" }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let secondary_options = options
        .iter()
        .find(|(name, _)| *name == value_primary)
        .map(|(_, children)| children.as_slice())
        .unwrap_or(&[]);
    let resolved_component_id =
        component_id.unwrap_or_else(|| "cascade-select-default".to_string());
    let primary_id = next_field_id("cascade-select-primary");
    let secondary_id = next_field_id("cascade-select-secondary");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-cascade-select", "data-component-id": resolved_component_id, "data-component-type": "cascade-select", "data-component-variant": variant,
            label { class: "field",
                span { class: "field-label", "一级" }
                select {
                    class: "field-input",
                    id: primary_id,
                    value: "{value_primary}",
                    disabled: disabled || readonly,
                    onchange: move |evt| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        onchange_primary.call(evt.value());
                        onchange_secondary.call(String::new());
                    },
                    {options.iter().map(|(name, _)| rsx! { option { value: name, "{name}" } })}
                }
            }
            label { class: "field",
                span { class: "field-label", "二级" }
                select {
                    class: "field-input",
                    id: secondary_id,
                    value: "{value_secondary}",
                    disabled: disabled || readonly,
                    onchange: move |evt| {
                        if input_event_blocked(disabled, readonly) {
                            return;
                        }
                        onchange_secondary.call(evt.value());
                    },
                    option { value: "", "请选择" }
                    {secondary_options.iter().map(|name| rsx! { option { value: name, "{name}" } })}
                }
            }
        }
    }
}

/// AddressPicker 组件。
#[component]
pub fn AddressPicker(
    value: String,
    regions: Vec<String>,
    onchange: EventHandler<String>,
    label: Option<String>,
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let label = label.unwrap_or_else(|| "地址".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "address-picker-default".to_string());
    let field_id = next_field_id("address-picker");
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-address-picker", "data-component-id": resolved_component_id, "data-component-type": "address-picker", "data-component-variant": variant,
            label { class: "field-label", r#for: field_id.as_str(), "{label}" }
            input {
                class: "field-input",
                id: field_id,
                value: "{value}",
                placeholder: "详细地址",
                disabled,
                readonly,
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    onchange.call(evt.value());
                }
            }
            if !regions.is_empty() {
                div { class: "address-picker-regions",
                    {regions.iter().map(|region| {
                        let region_value = shared_str(region);
                        rsx! {
                            button {
                                r#type: "button",
                                disabled,
                                onclick: move |_| {
                                    if input_event_blocked(disabled, readonly) {
                                        return;
                                    }
                                    onchange.call(region_value.to_string());
                                },
                                "{region}"
                            }
                        }
                    })}
                }
            }
        }
    }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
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
    let resolved_component_id = component_id.unwrap_or_else(|| "mention-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-mention", "data-component-id": resolved_component_id, "data-component-type": "mention", "data-component-variant": variant,
            input {
                class: "field-input",
                value: "{value}",
                placeholder: "输入 @ 提及…",
                disabled,
                readonly,
                oninput: move |evt| {
                    if input_event_blocked(disabled, readonly) {
                        return;
                    }
                    let value = evt.value();
                    let mentioned = value.contains('@');
                    oninput.call(value);
                    ontoggle.call(mentioned);
                }
            }
            if open && !disabled && !readonly {
                ul { class: "stitch-dropdown-menu", role: "listbox",
                    if visible.is_empty() {
                        li { class: "kpi-note", "无匹配" }
                    } else {
                        {visible.iter().map(|item| {
                            let name = shared_str(item);
                            rsx! {
                                li {
                                    button {
                                        r#type: "button",
                                        role: "option",
                                        onclick: move |_| {
                                            if input_event_blocked(disabled, readonly) {
                                                return;
                                            }
                                            onchoose.call(name.to_string());
                                            ontoggle.call(false);
                                        },
                                        "@{item}"
                                    }
                                }
                            }
                        })}
                    }
                }
            }
        }
    }
}
