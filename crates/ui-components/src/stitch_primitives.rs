//! Stitch `Dioxus Fullstack Suite`：31 类核心 + extended 扩展的跨端纯展示原语。
//!
//! `Card` 由 `ui-components::Card` 提供。这里不持有业务状态；开合、选中、输入
//! 等状态由调用方持有，变更通过 `EventHandler` 向上传递。
//! 第三方依赖仅 `QrCode` 使用 `qrcode` 的 SVG 渲染能力；其余组件不引入业务依赖。

use dioxus::prelude::*;
use std::collections::BTreeSet;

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
        label.clone()
    } else {
        String::new()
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

fn button_variant_class(variant: &str, disabled: bool) -> &'static str {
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

/// Dropdown 组件。
#[component]
pub fn Dropdown(
    label: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
) -> Element {
    rsx! {
        div { class: "stitch-dropdown",
            button {
                class: "stitch-dropdown-trigger",
                r#type: "button",
                aria_expanded: open.to_string(),
                aria_haspopup: "menu",
                onclick: move |_| ontoggle.call(!open),
                "{label}"
            }
            if open {
                ul { class: "stitch-dropdown-menu", role: "menu",
                    {items.iter().map(|item| rsx! { li { role: "menuitem", "{item}" } })}
                }
            }
        }
    }
}

/// Badge 组件。
#[component]
pub fn Badge(
    label: String,
    variant: Option<String>,
    count: Option<u32>,
    dot: Option<bool>,
) -> Element {
    let variant = variant.unwrap_or_else(|| "status".to_string());
    let variant = match variant.as_str() {
        "numeric" => "numeric",
        "success" => "success",
        "dot" => "dot",
        _ => "status",
    };
    let dot = dot.unwrap_or(variant == "dot");
    let component_id = match variant {
        "numeric" => "badge-numeric",
        "success" => "badge-success",
        "dot" => "badge-dot",
        _ => "badge-status",
    };
    rsx! { span { class: format!("badge stitch-badge badge-{variant}"), "data-component-id": component_id, "data-component-type": "badge", "data-component-variant": variant,
        if dot { span { class: "inline-block w-2 h-2 rounded-full bg-light-primary", aria_hidden: "true" } }
        if let Some(count) = count { span { class: "tabular-nums", "{count}" } } else if !label.is_empty() { span { "{label}" } }
    } }
}

/// Avatar 组件。
#[component]
pub fn Avatar(label: String, initials: Option<String>) -> Element {
    let text = initials.unwrap_or_else(|| label.chars().take(2).collect());
    rsx! { span { class: "stitch-avatar", aria_label: label, "{text}" } }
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
        error_id.clone()
    } else if has_description {
        description_id.clone()
    } else {
        None
    };
    rsx! { label { class: rendered_class, r#for: id.clone(), "data-component-id": component_id, "data-component-type": "input-field", "data-component-variant": if has_error { "error" } else if disabled { "disabled" } else if readonly { "readonly" } else { "text" },
        span { class: "field-label", "{label}" if required { span { class: "text-light-error", aria_hidden: "true", " *" } } }
        div { class: "input-field-control",
            if let Some(icon) = icon { span { class: "material-symbols-outlined input-field-icon", aria_hidden: "true", "{icon}" } }
            input { class: "field-input", id, r#type: input_type.unwrap_or_else(|| "text".to_string()), value: "{value}", placeholder, disabled, readonly, required, aria_invalid: has_error.to_string(), aria_describedby: describedby, oninput: move |evt| oninput.call(evt.value()) }
        }
        if let Some(error) = error.filter(|text| !text.is_empty()) { p { class: "form-field-message field-error text-light-error", id: error_id.clone(), role: "alert", "{error}" } } else if let Some(description) = description.filter(|text| !text.is_empty()) { p { class: "field-description kpi-note", id: description_id.clone(), "{description}" } }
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
        error_id.clone()
    } else if has_description {
        description_id.clone()
    } else {
        None
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: id.clone(),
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
                p { class: "field-error", id: error_id.clone(), role: "status", "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.clone(), "{description}" }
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
        label { class: rendered_class, r#for: id.clone(), "data-component-id": if checked { "checkbox-checked" } else { "checkbox-standard" }, "data-component-type": "checkbox", "data-component-variant": if checked { "checked" } else { "standard" },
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
        label { class: rendered_class, r#for: id.clone(), "data-component-id": "radio-standard", "data-component-type": "radio",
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
        label { class: rendered_class, r#for: id.clone(), "data-component-id": component_id, "data-component-type": "toggle", "data-component-variant": if has_description { "description" } else if checked { "on" } else { "standard" },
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
    let list = if has_ticks { list_id.clone() } else { None };
    let describedby = if has_error {
        error_id.clone()
    } else if description.as_ref().is_some_and(|text| !text.is_empty()) {
        description_id.clone()
    } else {
        None
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: id.clone(),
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
                if let Some(list_id) = list_id {
                    datalist { id: list_id, {ticks.iter().map(|tick| rsx! { option { value: "{tick}" } })} }
                }
            }
            if let Some(error) = error.filter(|text| !text.is_empty()) {
                p { class: "field-error", id: error_id, "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id, "{description}" }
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
        error_id.clone()
    } else if has_description {
        description_id.clone()
    } else {
        None
    };
    rsx! {
        label {
            class: rendered_class,
            r#for: id.clone(),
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
                p { class: "field-error", id: error_id, "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id, "{description}" }
            }
        }
    }
}

/// Table 组件。
#[component]
pub fn Table(
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    caption: Option<String>,
    empty_message: Option<String>,
    class: Option<String>,
    variant: Option<String>,
    id: Option<String>,
    selected_rows: Option<Vec<usize>>,
    ontoggle_row: Option<EventHandler<usize>>,
    ontoggle_all: Option<EventHandler<bool>>,
    sorted_column: Option<String>,
    sort_direction: Option<String>,
    onsort: Option<EventHandler<String>>,
) -> Element {
    let mut rendered_class = "stitch-table".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let rendered_variant = variant.unwrap_or_else(|| "standard".to_string());
    let selectable = rendered_variant == "sortable-selectable" || ontoggle_row.is_some();
    let sortable = rendered_variant == "sortable-selectable" || onsort.is_some();
    let selected_rows = selected_rows.unwrap_or_default();
    let all_selected = !rows.is_empty()
        && rows
            .iter()
            .enumerate()
            .all(|(index, _)| selected_rows.contains(&index));
    let any_selected = !selected_rows.is_empty();
    let rendered_sort_direction = sort_direction.unwrap_or_else(|| "asc".to_string());
    let leading_columns = usize::from(selectable);
    let column_count = headers.len().max(1) + leading_columns;
    let is_empty = rows.is_empty();
    let empty_message = empty_message.unwrap_or_else(|| "暂无数据".to_string());
    let component_id = if rendered_variant == "sortable-selectable" {
        "table-sortable-selectable"
    } else {
        "table-standard"
    };
    rsx! {
        table {
            class: rendered_class,
            id,
            "data-component-id": component_id,
            "data-component-type": "table",
            "data-component-variant": rendered_variant.clone(),
            if let Some(caption) = caption.filter(|text| !text.is_empty()) { caption { "{caption}" } }
            thead {
                tr {
                    if selectable {
                        th { class: "stitch-table-select-cell", scope: "col",
                            input {
                                r#type: "checkbox",
                                aria_label: "全选",
                                checked: all_selected,
                                aria_checked: if all_selected { "true" } else if any_selected { "mixed" } else { "false" },
                                disabled: is_empty,
                                onchange: move |evt| { if let Some(ontoggle_all) = ontoggle_all { ontoggle_all.call(evt.checked()); } },
                            }
                        }
                    }
                    {headers.iter().map(|h| {
                        let event_header = h.clone();
                        let is_sorted = sorted_column.as_ref().is_some_and(|column| column == h);
                        let aria_sort = if is_sorted { if rendered_sort_direction == "desc" { "descending" } else { "ascending" } } else { "" };
                        let icon = if !is_sorted || rendered_sort_direction == "desc" { "arrow_downward" } else { "arrow_upward" };
                        let sorted_class = if is_sorted { "stitch-table-sort active" } else { "stitch-table-sort" };
                        rsx! {
                            th { scope: "col", aria_sort,
                                if sortable {
                                    button {
                                        r#type: "button",
                                        class: sorted_class,
                                        onclick: move |_| { if let Some(onsort) = onsort { onsort.call(event_header.clone()); } },
                                        span { "{h}" }
                                        span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" }
                                    }
                                } else { "{h}" }
                            }
                        }
                    })}
                }
            }
            tbody {
                if is_empty {
                    tr { class: "stitch-table-empty", td { colspan: column_count.to_string(), class: "field-description", "{empty_message}" } }
                } else {
                    {rows.iter().enumerate().map(|(row_index, row)| {
                        let checked = selected_rows.contains(&row_index);
                        let row_class = if checked { "stitch-table-row-selected" } else { "" };
                        rsx! {
                            tr { class: row_class,
                                if selectable {
                                    td { class: "stitch-table-select-cell",
                                        input {
                                            r#type: "checkbox",
                                            aria_label: format!("选择第 {} 行", row_index + 1),
                                            checked,
                                            onchange: move |_| { if let Some(ontoggle_row) = ontoggle_row { ontoggle_row.call(row_index); } },
                                        }
                                    }
                                }
                                {row.iter().map(|cell| rsx! { td { "{cell}" } })}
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
) -> Element {
    let mut rendered_class = "stitch-accordion".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let base_id = id.clone().unwrap_or_else(|| "stitch-accordion".to_string());
    let trigger_id = format!("{base_id}-trigger");
    let body_id = format!("{base_id}-body");
    let rendered_variant = variant.unwrap_or_else(|| "single".to_string());
    rsx! {
        section {
            class: rendered_class,
            id,
            "data-component-id": if rendered_variant == "group" { "accordion-group" } else { "accordion-single" },
            "data-component-type": "accordion",
            "data-component-variant": rendered_variant,
            button {
                r#type: "button",
                id: trigger_id,
                class: "stitch-accordion-trigger",
                aria_expanded: open.to_string(),
                aria_controls: body_id.clone(),
                disabled: disabled.unwrap_or(false),
                onclick: move |_| { if !disabled.unwrap_or(false) { ontoggle.call(!open); } },
                span { "{title}" }
                span { class: "material-symbols-outlined stitch-accordion-icon", aria_hidden: "true", "expand_more" }
            }
            if open {
                div { class: "stitch-accordion-body", id: body_id.clone(),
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
) -> Element {
    let item_count = items.len();
    let mut rendered_class = "stitch-tabs".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let base_id = id.clone().unwrap_or_else(|| "stitch-tabs".to_string());
    let accessible_label = aria_label.unwrap_or_else(|| "标签页".to_string());
    let rendered_variant = variant.unwrap_or_else(|| "horizontal".to_string());
    let component_id = if rendered_variant == "with-icon" {
        "tabs-with-icon"
    } else {
        "tabs-horizontal"
    };
    let is_disabled = disabled.unwrap_or(false);
    let icons = icons.unwrap_or_default();
    let panels = panels.unwrap_or_default();
    let has_panels = !panels.is_empty();
    let active_index = items.iter().position(|item| item == &active).unwrap_or(0);
    let active_button_id = format!("{base_id}-tab-{active_index}");
    let active_panel_id = format!("{base_id}-panel-{active_index}");
    let tab_buttons = rsx! {
        {items.iter().enumerate().map(|(index, item)| {
            let item = item.clone();
            let event_item = item.clone();
            let keydown_items = items.clone();
            let selected = active == item;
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
                    onclick: move |_| { if !is_disabled { onchange.call(event_item.clone()); } },
                    onkeydown: move |evt| {
                        if keydown_disabled { return; }
                        let next_index = match evt.key() {
                            dioxus::html::Key::ArrowRight => Some(if item_count == 0 { 0 } else { (index + 1) % item_count }),
                            dioxus::html::Key::ArrowLeft => Some(if item_count == 0 { 0 } else { (index + item_count - 1) % item_count }),
                            dioxus::html::Key::Home => Some(0),
                            dioxus::html::Key::End => Some(item_count.saturating_sub(1)),
                            _ => None,
                        };
                        if let Some(next_index) = next_index { if let Some(value) = keydown_items.get(next_index).cloned() { evt.prevent_default(); onchange.call(value); } }
                    },
                    if let Some(icon) = icon { span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" } }
                    span { class: "stitch-tab-label", "{item}" }
                }
            }
        })}
    };
    let active_panel = panels.get(active_index).cloned().unwrap_or_default();
    if has_panels {
        rsx! {
            div { class: rendered_class, id, "data-component-id": component_id, "data-component-type": "tabs", "data-component-variant": rendered_variant,
                div { class: "stitch-tablist", role: "tablist", aria_label: accessible_label, {tab_buttons} }
                div { class: "stitch-tab-panel", role: "tabpanel", id: active_panel_id, aria_labelledby: active_button_id, tabindex: "0",
                    p { class: "field-description kpi-note", "{active_panel}" }
                }
            }
        }
    } else {
        rsx! {
            div { class: rendered_class, id, role: "tablist", aria_label: accessible_label, "data-component-id": component_id, "data-component-type": "tabs", "data-component-variant": rendered_variant, {tab_buttons} }
        }
    }
}

/// Breadcrumb 组件。
#[component]
pub fn Breadcrumb(items: Vec<String>) -> Element {
    let len = items.len();
    rsx! {
        nav { class: "stitch-breadcrumb", aria_label: "breadcrumb",
            {items.iter().enumerate().map(|(i, item)| rsx! {
                span {
                    if i + 1 < len { "{item} / " } else { "{item}" }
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
) -> Element {
    rsx! {
        div { class: "stitch-drawer", onkeydown: move |evt| { if evt.key() == dioxus::html::Key::Escape { evt.prevent_default(); ontoggle.call(false); } },
            button { r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "dialog", onclick: move |_| ontoggle.call(!open), "{title}" }
            if open { aside { class: "stitch-drawer-panel", role: "dialog", aria_label: title, {children} } }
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
) -> Element {
    rsx! {
        div { class: "stitch-modal-wrap", onkeydown: move |evt| { if evt.key() == dioxus::html::Key::Escape { evt.prevent_default(); ontoggle.call(false); } },
            button { r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "dialog", onclick: move |_| ontoggle.call(!open), "{title}" }
            if open {
                div { class: "stitch-modal", role: "dialog", aria_modal: "true", aria_label: title,
                    h3 { "{title}" }
                    {children}
                }
            }
        }
    }
}

/// Tooltip 组件。
#[component]
pub fn Tooltip(label: String, tip: String) -> Element {
    rsx! {
        span { class: "stitch-tooltip", title: "{tip}",
            "{label}"
            span { class: "stitch-tooltip-tip", "{tip}" }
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
) -> Element {
    let variant = variant.unwrap_or_else(|| "default".to_string());
    let variant = match variant.as_str() {
        "success" => "success",
        "error" => "error",
        _ => "default",
    };
    let icon = match variant {
        "success" => "check_circle",
        "error" => "error",
        _ => "info",
    };
    let component_id = format!("toast-{variant}");
    rsx! { div { class: format!("stitch-toast toast-{variant}"), role: if variant == "error" { "alert" } else { "status" }, "data-component-id": component_id, "data-component-type": "toast", "data-component-variant": variant,
        span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" }
        div { class: "toast-body", if let Some(title) = title { strong { "{title}" } } p { class: "m-0", "{message}" } }
        if let Some(actions) = actions { div { class: "toast-actions", {actions} } }
        if let Some(onclose) = onclose { button { class: "btn-ghost", r#type: "button", aria_label: "关闭通知", onclick: move |evt| onclose.call(evt), "×" } }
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
) -> Element {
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
    let component_id = format!("alert-{variant}");
    let tone_class = match variant {
        "success" => {
            "bg-light-surface-container-lowest border-light-tertiary text-light-on-surface"
        }
        "warning" => "bg-light-surface-container text-light-on-surface border-warning",
        "error" => "bg-light-error-container text-light-on-error-container border-light-error",
        _ => "bg-light-surface-container-low text-light-on-surface border-light-outline-variant",
    };
    rsx! { div { class: format!("stitch-alert flex items-center justify-between gap-gutter-md border rounded-md px-gutter-md py-gutter-sm {tone_class}"), role: "alert", "data-component-id": component_id, "data-component-type": "alert", "data-component-variant": variant,
        div { class: "flex items-center gap-gutter-sm min-w-0", span { class: "material-symbols-outlined text-title-md shrink-0", aria_hidden: "true", "{icon}" } div { class: "min-w-0", if let Some(title) = title { strong { "{title}" } } p { class: "m-0 font-body text-body-md", "{message}" } } }
        if let Some(actions) = actions { div { class: "flex items-center gap-gutter-xs shrink-0", {actions} } }
        if let Some(onclose) = onclose { button { class: "btn-ghost", r#type: "button", aria_label: "关闭提示", onclick: move |evt| onclose.call(evt), "×" } }
    } }
}

/// Loading 组件。
#[component]
pub fn Loading(label: String) -> Element {
    rsx! { span { class: "stitch-loading", role: "status", "{label}" } }
}

/// Skeleton 组件。
#[component]
pub fn Skeleton() -> Element {
    rsx! { div { class: "stitch-skeleton", aria_hidden: "true" } }
}

/// DropdownMenu 组件。
#[component]
pub fn DropdownMenu(
    label: String,
    items: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "stitch-dropdown stitch-dropdown-menu-root",
            button { class: "btn-outline", r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "menu", onclick: move |_| ontoggle.call(!open), "{label}" }
            if open {
                ul { class: "stitch-dropdown-menu dropdown-content menu", role: "menu",
                    {items.iter().map(|item| {
                        let value = item.clone();
                        rsx! {
                            li {
                                button { r#type: "button", role: "menuitem", onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{item}" }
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
) -> Element {
    let query_value = query.to_lowercase();
    let mut active_index = use_signal(|| 0_usize);
    if !open {
        return rsx! {};
    }
    let filtered_items = items
        .iter()
        .filter(|item| query_value.is_empty() || item.to_lowercase().contains(&query_value))
        .cloned()
        .collect::<Vec<_>>();
    let item_count = filtered_items.len();
    let current_active = active_index().min(item_count.saturating_sub(1));
    let keydown_items = filtered_items.clone();
    let active_descendant = if item_count == 0 {
        None
    } else {
        Some(format!("command-palette-option-{current_active}"))
    };
    rsx! {
        div { class: "stitch-modal command-palette", role: "dialog", aria_modal: "true", aria_label: "全局命令面板",
            onkeydown: move |evt| {
                match evt.key() {
                    dioxus::html::Key::Escape => { evt.prevent_default(); ontoggle.call(false); }
                    dioxus::html::Key::ArrowDown => { evt.prevent_default(); if item_count > 0 { active_index.set((current_active + 1).min(item_count - 1)); } }
                    dioxus::html::Key::ArrowUp => { evt.prevent_default(); if item_count > 0 { active_index.set(current_active.saturating_sub(1)); } }
                    dioxus::html::Key::Enter => { if let Some(value) = keydown_items.get(current_active).cloned() { evt.prevent_default(); onchoose.call(value); ontoggle.call(false); } }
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
                oninput: move |evt| { onquery.call(evt.value()); active_index.set(0); },
            }
            ul { class: "menu-sm", role: "listbox", id: "command-palette-list", aria_label: "诊断快捷指令",
                if filtered_items.is_empty() { li { class: "kpi-note", "无匹配" } }
                {filtered_items.iter().enumerate().map(|(index, item)| {
                    let value = item.clone();
                    let selected = index == current_active;
                    let class = if selected { "menu-item active" } else { "menu-item" };
                    rsx! { li { button { id: format!("command-palette-option-{index}"), class, r#type: "button", role: "option", aria_selected: selected.to_string(), onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{item}" } } }
                })}
            }
            button { class: "btn-ghost", r#type: "button", onclick: move |_| ontoggle.call(false), "ESC" }
        }
    }
}

fn pagination_items(page: u32, total: u32, max_visible: usize) -> Vec<Option<u32>> {
    let total = total.max(1);
    let page = page.clamp(1, total);
    if total as usize <= max_visible {
        return (1..=total).map(Some).collect();
    }

    let target = max_visible.max(3);
    let mut selected = BTreeSet::new();
    selected.insert(1);
    selected.insert(total);
    selected.insert(page);

    if selected.len() < target {
        selected.insert(page.saturating_sub(1).max(1));
    }
    if selected.len() < target && page < total {
        selected.insert(page + 1);
    }
    for candidate in 1..=total {
        if selected.len() >= target {
            break;
        }
        selected.insert(candidate);
    }

    let mut items = Vec::new();
    let mut previous = 0;
    for current in selected {
        if current > previous + 1 {
            items.push(None);
        }
        items.push(Some(current));
        previous = current;
    }
    items
}

/// Pagination 组件。
#[component]
pub fn Pagination(
    page: u32,
    total: u32,
    onchange: EventHandler<u32>,
    aria_label: Option<String>,
    class: Option<String>,
    page_size: Option<u32>,
    total_items: Option<u32>,
    summary: Option<String>,
    variant: Option<String>,
    max_visible: Option<usize>,
) -> Element {
    let total = total.max(1);
    let page = page.clamp(1, total);
    let at_start = page == 1;
    let at_end = page == total;
    let mut rendered_class = "stitch-pagination pager".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let rendered_variant = variant.unwrap_or_else(|| "default".to_string());
    let range_label = if let Some(summary) = summary.filter(|text| !text.is_empty()) {
        summary
    } else if let Some(total_items) = total_items {
        let page_size = page_size.unwrap_or(10).max(1);
        let first = if total_items == 0 {
            0
        } else {
            page.saturating_sub(1) * page_size + 1
        };
        let last = page.saturating_mul(page_size).min(total_items);
        format!("第 {first}–{last} 条，共 {total_items} 条记录")
    } else {
        String::new()
    };
    let has_range_label = !range_label.is_empty();
    let items = pagination_items(page, total, max_visible.unwrap_or(total as usize));
    rsx! {
        nav { class: rendered_class, aria_label: aria_label.unwrap_or_else(|| "分页".to_string()), "data-component-id": if rendered_variant == "dark-mobile" { "pagination-dark-mobile" } else { "pagination-default" }, "data-component-type": "pagination", "data-component-variant": rendered_variant,
            if has_range_label { span { class: "pagination-summary field-description", "{range_label}" } }
            span { class: "pagination-controls",
                button { r#type: "button", disabled: at_start, aria_label: "上一页", onclick: move |_| onchange.call(page - 1), "上一页" }
                {items.iter().map(|item| match item {
                    Some(n) => {
                        let n = *n;
                        let class = if n == page { "active" } else { "" };
                        let current = n == page;
                        rsx! { button { class, r#type: "button", aria_current: if current { "page" } else { "" }, onclick: move |_| onchange.call(n), "{n}" } }
                    }
                    None => rsx! { span { class: "pagination-ellipsis", aria_hidden: "true", "…" } },
                })}
                button { r#type: "button", disabled: at_end, aria_label: "下一页", onclick: move |_| onchange.call(page + 1), "下一页" }
            }
        }
    }
}

/// CodeBlock 组件。
#[component]
pub fn CodeBlock(
    code: String,
    language: String,
    filename: String,
    oncopy: EventHandler<String>,
) -> Element {
    let code_to_copy = code.clone();
    rsx! {
        section { class: "stitch-code-block code-block-shell",
            header { class: "stitch-code-head",
                span { class: "mono", "{filename}" }
                span { class: "badge", "{language}" }
                button { class: "btn-ghost", r#type: "button", aria_label: "复制代码", onclick: move |_| oncopy.call(code_to_copy.clone()), "复制" }
            }
            pre { class: "code-block", code { "{code}" } }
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
        if let Some(error_id) = error_id.clone() {
            describedby_parts.push(error_id);
        }
    } else if has_description {
        if let Some(description_id) = description_id.clone() {
            describedby_parts.push(description_id);
        }
    }
    if show_counter {
        if let Some(counter_id) = counter_id.clone() {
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
            r#for: id.clone(),
            "data-component-id": component_id,
            "data-component-type": "textarea",
            "data-component-variant": rendered_variant,
            div { class: "textarea-header",
                span { class: "field-label", "{label}" if required.unwrap_or(false) { span { class: "text-light-error", aria_hidden: "true", " *" } } }
                if show_counter { span { class: "textarea-counter field-description", id: counter_id.clone(), "{char_count} / {counter_max}" } }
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
                p { class: "field-error", id: error_id.clone(), role: "status", "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id.clone(), "{description}" }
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
        error_id.clone()
    } else if has_description {
        description_id.clone()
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
            r#for: id.clone(),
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
                p { class: "field-error", id: error_id, "{error}" }
            } else if let Some(description) = description.filter(|text| !text.is_empty()) {
                p { class: "field-description kpi-note", id: description_id, "{description}" }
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
) -> Element {
    rsx! {
        div { class: "stitch-context-menu",
            button {
                r#type: "button",
                aria_expanded: open.to_string(),
                aria_haspopup: "menu",
                onclick: move |_| ontoggle.call(!open),
                oncontextmenu: move |evt| { evt.prevent_default(); ontoggle.call(true); },
                "{label}"
            }
            if open {
                ul { class: "stitch-dropdown-menu", role: "menu",
                    {items.iter().map(|item| {
                        let value = item.clone();
                        rsx! { li { button { r#type: "button", role: "menuitem", onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{item}" } } }
                    })}
                }
            }
        }
    }
}

/// ServerAction 组件。
#[component]
pub fn ServerAction(
    label: String,
    pending: bool,
    success: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let disabled = pending;
    rsx! {
        div { class: "stitch-server-action",
            button { class: "btn-primary", r#type: "button", disabled, aria_busy: pending.to_string(), onclick: move |evt| { if let Some(onclick) = onclick { onclick.call(evt); } }, if pending { "体检中…" } else { "{label}" } }
            if let Some(success) = success { span { class: "badge", role: "status", "{success}" } }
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
) -> Element {
    if !open {
        return rsx! {};
    }
    let cancel_label = cancel_label.unwrap_or_else(|| "取消".to_string());
    let destructive = destructive.unwrap_or(false);
    let confirm_class = if destructive {
        "px-gutter-md py-2 rounded-lg bg-light-error text-light-on-error font-label text-label-md"
    } else {
        "px-gutter-md py-2 rounded-lg bg-light-primary text-light-on-primary font-label text-label-md hover:bg-light-primary-container"
    };
    let component_id = if destructive {
        "confirm-dialog-dark"
    } else {
        "confirm-dialog-default"
    };
    rsx! {
        div {
            class: "stitch-confirm-dialog bg-light-surface-container-lowest border border-light-outline-variant rounded-xl p-gutter-lg flex flex-col gap-gutter-md shadow-sm max-w-md w-full",
            role: "alertdialog",
            aria_modal: "true",
            aria_label: title.clone(),
            "data-component-id": component_id,
            "data-component-type": "confirm-dialog",
            "data-component-variant": if destructive { "destructive" } else { "default" },
            onkeydown: move |evt| { if evt.key() == dioxus::html::Key::Escape { ontoggle.call(false); } },
            div { class: "flex items-start gap-gutter-sm",
                div { class: "w-10 h-10 rounded-lg bg-light-error-container text-light-on-error-container flex items-center justify-center shrink-0", aria_hidden: "true",
                    span { class: "material-symbols-outlined text-title-lg", "warning" }
                }
                div { class: "flex flex-col gap-1",
                    h3 { class: "font-headline text-title-md text-light-on-surface", "{title}" }
                    p { class: "font-body text-body-sm text-light-on-surface-variant", "{description}" }
                }
            }
            div { class: "flex items-center justify-end gap-gutter-xs flex-wrap",
                button { class: "px-gutter-md py-2 rounded-lg border border-light-outline-variant text-light-on-surface font-label text-label-md", r#type: "button", onclick: move |_| ontoggle.call(false), "{cancel_label}" }
                button { class: confirm_class, r#type: "button", onclick: move |evt| { onconfirm.call(evt); ontoggle.call(false); }, "{confirm_label}" }
            }
        }
    }
}

/// CopyButton 组件。
#[component]
pub fn CopyButton(
    label: String,
    copied: bool,
    copied_label: Option<String>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let component_id = if copied {
        "copy-button-copied"
    } else {
        "copy-button-default"
    };
    let shown_label = if copied {
        copied_label.unwrap_or_else(|| "已复制".to_string())
    } else {
        label
    };
    let class = if copied {
        "stitch-copy-button inline-flex items-center gap-gutter-xs px-gutter-md py-2 rounded-lg bg-light-surface-container-low border border-light-tertiary text-light-tertiary font-label text-label-md"
    } else {
        "stitch-copy-button inline-flex items-center gap-gutter-xs px-gutter-md py-2 rounded-lg bg-light-surface-container-lowest border border-light-outline-variant text-light-on-surface font-label text-label-md"
    };
    rsx! {
        button {
            class,
            r#type: "button",
            aria_label: if copied { "已复制" } else { "复制" },
            "data-component-id": component_id,
            "data-component-type": "copy-button",
            "data-component-variant": if copied { "copied" } else { "default" },
            onclick: move |evt| onclick.call(evt),
            span { class: "material-symbols-outlined text-title-md", aria_hidden: "true", if copied { "check" } else { "content_copy" } }
            span { class: "font-label text-label-md", "{shown_label}" }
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

fn apply_bounds(value: i64, min: Option<i64>, max: Option<i64>) -> i64 {
    let value = min.map_or(value, |min| value.max(min));
    max.map_or(value, |max| value.min(max))
}

/// Progress 组件。
#[component]
pub fn Progress(
    label: String,
    value: u32,
    max: Option<u32>,
    id: Option<String>,
    class: Option<String>,
    description: Option<String>,
    variant: Option<String>,
    aria_label: Option<String>,
) -> Element {
    let max = max.unwrap_or(100).max(1);
    let value = value.clamp(0, max);
    let percent = value as f32 / max as f32 * 100.0;
    let rendered_variant = variant.unwrap_or_else(|| "default".to_string());
    let is_dark = rendered_variant == "dark";
    let mut rendered_class = if is_dark {
        "stitch-progress stitch-progress-dark bg-dark-surface-container border-dark-outline-variant border rounded-lg p-gutter-md flex flex-col gap-gutter-xs max-w-md w-full".to_string()
    } else {
        "stitch-progress bg-light-surface-container-lowest border border-light-outline-variant rounded-lg p-gutter-md flex flex-col gap-gutter-xs max-w-md w-full".to_string()
    };
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let accessible_label = aria_label.as_deref().unwrap_or(label.as_str());
    let label_class = if is_dark {
        "font-label text-label-md text-dark-on-surface"
    } else {
        "font-label text-label-md text-light-on-surface"
    };
    let value_class = if is_dark {
        "font-code text-code-sm text-dark-secondary tabular-nums"
    } else {
        "font-code text-code-sm text-light-primary tabular-nums"
    };
    let track_class = if is_dark {
        "w-full h-2 rounded-full bg-dark-surface-container-high overflow-hidden"
    } else {
        "w-full h-2 rounded-full bg-light-surface-container-high overflow-hidden"
    };
    let bar_class = if is_dark {
        "h-full bg-dark-secondary rounded-full"
    } else {
        "h-full bg-light-primary rounded-full"
    };
    let description_class = if is_dark {
        "field-description kpi-note text-dark-on-surface-variant"
    } else {
        "field-description kpi-note"
    };
    rsx! {
        div { class: rendered_class, id, "data-component-id": if is_dark { "progress-dark" } else { "progress-default" }, "data-component-type": "progress", "data-component-variant": rendered_variant,
            div { class: "flex items-center justify-between",
                span { class: label_class, "{label}" }
                span { class: value_class, "{percent:.0}%" }
            }
            div { class: track_class, role: "progressbar", aria_valuenow: value.to_string(), aria_valuemin: "0", aria_valuemax: max.to_string(), aria_label: accessible_label,
                div { class: bar_class, style: format!("width: {percent:.1}%;") }
            }
            if let Some(description) = description.filter(|text| !text.is_empty()) { p { class: description_class, "{description}" } }
        }
    }
}

/// Steps 组件。
#[component]
pub fn Steps(items: Vec<String>, current: usize, aria_label: Option<String>) -> Element {
    let current = current.min(items.len().saturating_sub(1));
    let aria_label = aria_label.unwrap_or_else(|| "步骤".to_string());
    rsx! {
        ol { class: "stitch-steps", aria_label, "data-component-id": "steps-default", "data-component-type": "steps", "data-component-variant": "default",
            {items.iter().enumerate().map(|(index, item)| {
                let done = index < current;
                let active = index == current;
                let class = if done { "done" } else if active { "active" } else { "" };
                let state = if done { "已完成" } else if active { "进行中" } else { "待处理" };
                let number_label = if done { "✓".to_string() } else { (index + 1).to_string() };
                rsx! {
                    li { class, key: "{index}", aria_current: if active { "step" } else { "" }, aria_label: format!("{item} · {state}"),
                        span { class: "step-number", aria_hidden: "true", "{number_label}" }
                        span { class: "step-label", "{item}" }
                    }
                }
            })}
        }
    }
}

/// SegmentedControl 组件。
#[component]
pub fn SegmentedControl(
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "选项".to_string());
    rsx! {
        div { class: "stitch-segmented-control", role: "radiogroup", aria_label, "data-component-id": "segmented-control-default", "data-component-type": "segmented-control", "data-component-variant": "default",
            {items.iter().map(|item| {
                let value = item.clone();
                let event_item = item.clone();
                let selected = active == *item;
                let class = if selected { "selected" } else { "" };
                rsx! {
                    button { class, r#type: "button", role: "radio", aria_checked: selected.to_string(), onclick: move |_| onchange.call(event_item.clone()), "{value}" }
                }
            })}
        }
    }
}

/// PageHeader 组件。
#[component]
pub fn PageHeader(
    title: String,
    description: Option<String>,
    badge: Option<String>,
    actions: Option<Element>,
    onback: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        header { class: "stitch-page-header w-full p-5 rounded-lg bg-light-surface-container-lowest border border-light-outline-variant flex flex-wrap items-center justify-between gap-4", "data-component-id": "page-header-default", "data-component-type": "page-header", "data-component-variant": "default",
            div { class: "flex items-start gap-3 min-w-0",
                if let Some(onback) = onback {
                    button { class: "mt-0.5 inline-flex items-center justify-center w-9 h-9 rounded-lg border border-light-outline-variant text-light-on-surface", r#type: "button", aria_label: "返回上一页", onclick: move |evt| onback.call(evt),
                        span { class: "material-symbols-outlined text-lg", aria_hidden: "true", "arrow_back" }
                    }
                }
                div { class: "min-w-0",
                    div { class: "flex items-center gap-2.5 flex-wrap",
                        h1 { class: "m-0 font-headline text-headline-md text-light-on-surface", "{title}" }
                        if let Some(badge) = badge { span { class: "px-2 py-0.5 rounded-full bg-light-tertiary-container text-light-on-tertiary-container font-label text-label-sm", "{badge}" } }
                    }
                    if let Some(description) = description { p { class: "m-0 mt-1 font-body text-body-sm text-light-on-surface-variant", "{description}" } }
                }
            }
            if let Some(actions) = actions { div { class: "flex items-center gap-2 flex-wrap", {actions} } }
        }
    }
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
                            let option_value = option.clone();
                            let selected = option.to_lowercase() == query;
                            rsx! {
                                li {
                                    button { r#type: "button", role: "option", aria_selected: selected.to_string(), onclick: move |_| { onchange.call(option_value.clone()); ontoggle.call(false); }, "{option}" }
                                }
                            }
                        })}
                    }
                }
            }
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

/// ResultView 组件。
#[component]
pub fn ResultView(
    title: String,
    description: Option<String>,
    status: Option<String>,
    actions: Option<Element>,
) -> Element {
    let status = status.unwrap_or_else(|| "success".to_string());
    let icon = match status.as_str() {
        "error" | "danger" => "error",
        "warning" => "warning",
        "info" => "info",
        _ => "check_circle",
    };
    let tone = match status.as_str() {
        "error" | "danger" => "error",
        "warning" => "warning",
        "info" => "info",
        _ => "success",
    };
    rsx! {
        section { class: format!("stitch-result result-{tone}"), role: "status", "data-component-id": "result-default", "data-component-type": "result", "data-component-variant": tone,
            div { class: format!("result-icon result-icon-{tone}"), aria_hidden: "true", span { class: "material-symbols-outlined", "{icon}" } }
            div { class: "result-body",
                h2 { class: "m-0 font-headline text-title-lg text-light-on-surface", "{title}" }
                if let Some(description) = description { p { class: "m-0 mt-1 font-body text-body-sm text-light-on-surface-variant", "{description}" } }
            }
            if let Some(actions) = actions { div { class: "result-actions", {actions} } }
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
                let current = value.clone();
                let slot_value = slot_value.clone();
                rsx! {
                    input {
                        key: "{index}",
                        class: "otp-slot",
                        r#type: "text",
                        value: slot_value,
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

fn replace_otp_character(current: &str, index: usize, incoming: &str) -> String {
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

fn password_strength_score(value: &str, min_length: usize) -> u32 {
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

fn has_uppercase_and_lowercase(value: &str) -> bool {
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
    let keydown_value = value.clone();
    let click_value = value.clone();
    rsx! {
        div { class: "stitch-tag-input", "data-component-id": "tag-input-default", "data-component-type": "tag-input", "data-component-variant": "default",
            div { class: "tag-list", id: "stitch-tags",
                {tags.iter().map(|tag| {
                    let tag = tag.clone();
                    let remove_tag = tag.clone();
                    rsx! { span { class: "stitch-tag", key: "{tag}", Badge { label: tag.clone() } button { r#type: "button", aria_label: format!("移除标签 {tag}"), onclick: move |_| onremove.call(remove_tag.clone()), "×" } } }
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
    let previous_month = shift_month(&month_label, -1);
    let next_month = shift_month(&month_label, 1);
    let weekdays = ["日", "一", "二", "三", "四", "五", "六"];
    rsx! {
        section { class: "stitch-calendar", aria_label: "日历", "data-component-id": "calendar-default", "data-component-type": "calendar", "data-component-variant": "default",
            header { class: "calendar-head",
                button { r#type: "button", aria_label: "上一个月", onclick: move |_| { if let Some(onmonthchange) = onmonthchange { onmonthchange.call(previous_month.clone()); } }, "‹" }
                strong { "{month_label}" }
                button { r#type: "button", aria_label: "下一个月", onclick: move |_| { if let Some(onmonthchange) = onmonthchange { onmonthchange.call(next_month.clone()); } }, "›" }
            }
            div { class: "calendar-grid calendar-weekdays", aria_hidden: "true", {weekdays.iter().map(|day| rsx! { span { "{day}" } })} }
            div { class: "calendar-grid",
                {(0..leading_blanks).map(|index| rsx! { span { class: "calendar-blank", key: "blank-{index}" } })}
                {(1..=days).map(|day| {
                    let day_value = format!("{year:04}-{month_number:02}-{day:02}");
                    let selected = value == day_value;
                    rsx! { button { class: if selected { "calendar-day selected" } else { "calendar-day" }, key: "{day}", r#type: "button", aria_pressed: selected.to_string(), aria_label: day_value.as_str(), onclick: move |_| onchange.call(day_value.clone()), "{day}" } }
                })}
            }
        }
    }
}

fn parse_month(value: &str) -> Option<(i32, u32)> {
    let mut parts = value.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    Some((year, month))
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

fn weekday(year: i32, month: u32, day: u32) -> usize {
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

fn shift_month(month: &str, delta: i32) -> String {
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
        Some(end.clone())
    };
    let end_min = if start.is_empty() {
        None
    } else {
        Some(start.clone())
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

/// Divider 组件。
#[component]
pub fn Divider(label: Option<String>, vertical: Option<bool>) -> Element {
    let vertical = vertical.unwrap_or(false);
    let class = if vertical {
        "stitch-divider vertical"
    } else {
        "stitch-divider"
    };
    let component_id = if label.is_some() {
        "divider-labeled"
    } else {
        "divider-default"
    };
    let variant = if vertical {
        "vertical"
    } else if label.is_some() {
        "labeled"
    } else {
        "default"
    };
    rsx! {
        div { class, role: "separator", aria_orientation: if vertical { "vertical" } else { "horizontal" }, "data-component-id": component_id, "data-component-type": "divider", "data-component-variant": variant,
            if let Some(label) = label { span { class: "divider-label", "{label}" } }
        }
    }
}

/// List 组件。
#[component]
pub fn List(items: Vec<String>, title: Option<String>, ordered: Option<bool>) -> Element {
    let ordered = ordered.unwrap_or(false);
    let variant = if ordered { "ordered" } else { "default" };
    rsx! {
        section { class: "stitch-list", "data-component-id": "list-default", "data-component-type": "list", "data-component-variant": variant,
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            if ordered {
                ol { class: "stitch-list-items", {items.iter().map(|item| rsx! { li { "{item}" } })} }
            } else {
                ul { class: "stitch-list-items", {items.iter().map(|item| rsx! { li { "{item}" } })} }
            }
        }
    }
}

/// Descriptions 组件。
#[component]
pub fn Descriptions(items: Vec<(String, String)>, title: Option<String>) -> Element {
    rsx! {
        section { class: "stitch-descriptions", "data-component-id": "descriptions-default", "data-component-type": "descriptions", "data-component-variant": "default",
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            dl { class: "descriptions-grid",
                {items.iter().map(|(key, value)| rsx! { div { class: "description-item", dt { "{key}" } dd { "{value}" } } })}
            }
        }
    }
}

/// KeyValue 组件。
#[component]
pub fn KeyValue(items: Vec<(String, String)>, title: Option<String>) -> Element {
    rsx! {
        section { class: "stitch-key-value", "data-component-id": "key-value-default", "data-component-type": "key-value", "data-component-variant": "default",
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            div { class: "key-value-list",
                {items.iter().map(|(key, value)| rsx! { div { class: "key-value-row", span { class: "key-value-key", "{key}" } span { class: "key-value-value", "{value}" } } })}
            }
        }
    }
}

/// StatCard 组件。
#[component]
pub fn StatCard(
    label: String,
    value: String,
    note: Option<String>,
    trend: Option<String>,
) -> Element {
    rsx! {
        article { class: "stitch-stat-card", "data-component-id": "stat-card-default", "data-component-type": "stat-card", "data-component-variant": "default",
            span { class: "field-label", "{label}" }
            strong { class: "stat-card-value", "{value}" }
            if let Some(note) = note { span { class: "kpi-note", "{note}" } }
            if let Some(trend) = trend { span { class: "stat-card-trend", "{trend}" } }
        }
    }
}

/// StatisticTrend 组件。
#[component]
pub fn StatisticTrend(
    label: String,
    value: String,
    delta: String,
    direction: Option<String>,
    note: Option<String>,
) -> Element {
    let direction = direction.unwrap_or_else(|| "up".to_string());
    let icon = match direction.as_str() {
        "down" => "↓",
        "neutral" => "→",
        _ => "↑",
    };
    let trend = match direction.as_str() {
        "down" => "down",
        "neutral" => "neutral",
        _ => "up",
    };
    let component_id = format!("statistic-trend-{trend}");
    rsx! {
        article { class: format!("stitch-statistic-trend trend-{trend}"), "data-component-id": component_id, "data-component-type": "statistic-trend", "data-component-variant": trend,
            div { class: "statistic-trend-head", span { class: "field-label", "{label}" } span { class: "statistic-trend-delta", aria_label: format!("{trend} {delta}"), "{icon} {delta}" } }
            strong { class: "stat-card-value", "{value}" }
            if let Some(note) = note { span { class: "kpi-note", "{note}" } }
        }
    }
}

/// Sparkline 组件。
#[component]
pub fn Sparkline(
    values: Vec<f32>,
    width: Option<f32>,
    height: Option<f32>,
    aria_label: Option<String>,
) -> Element {
    let width = width.unwrap_or(120.0).max(1.0);
    let height = height.unwrap_or(32.0).max(1.0);
    let points = sparkline_points(&values, width, height);
    let aria_label = aria_label.unwrap_or_else(|| "趋势图".to_string());
    let view_box = format!("0 0 {width} {height}");
    let width_attr = width.to_string();
    let height_attr = height.to_string();
    rsx! {
        svg { class: "stitch-sparkline", view_box, width: width_attr, height: height_attr, role: "img", "aria-label": aria_label, "data-component-id": "sparkline-default", "data-component-type": "sparkline", "data-component-variant": "default",
            polyline { points, fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
        }
    }
}

fn sparkline_points(values: &[f32], width: f32, height: f32) -> String {
    if values.is_empty() {
        return String::new();
    }
    if values.len() == 1 {
        return format!("0,{} {width},{}", height / 2.0, height / 2.0);
    }
    let min = values.iter().copied().fold(f32::INFINITY, f32::min);
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let last_index = (values.len() - 1) as f32;
    if (max - min).abs() < f32::EPSILON {
        return values
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let x = index as f32 / last_index * width;
                format!("{x:.2},{:.2}", height / 2.0)
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    let range = max - min;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = index as f32 / last_index * width;
            let y = height - ((*value - min) / range * height);
            format!("{x:.2},{y:.2}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Timeline 组件。
#[component]
pub fn Timeline(items: Vec<String>, title: Option<String>) -> Element {
    rsx! {
        section { class: "stitch-timeline", "data-component-id": "timeline-default", "data-component-type": "timeline", "data-component-variant": "default",
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            ol { class: "timeline-list",
                {items.iter().enumerate().map(|(index, item)| rsx! { li { key: "{index}", span { class: "timeline-dot", aria_hidden: "true" } span { class: "timeline-content", "{item}" } } })}
            }
        }
    }
}

/// SplitPane 组件。
#[component]
pub fn SplitPane(
    left: Element,
    right: Element,
    title: Option<String>,
    orientation: Option<String>,
) -> Element {
    let orientation = orientation.unwrap_or_else(|| "horizontal".to_string());
    let vertical = orientation == "vertical";
    let class = if vertical {
        "stitch-split-pane vertical"
    } else {
        "stitch-split-pane horizontal"
    };
    rsx! {
        section { class, "data-component-id": if vertical { "split-pane-dark" } else { "split-pane-default" }, "data-component-type": "split-pane", "data-component-variant": if vertical { "vertical" } else { "horizontal" },
            if let Some(title) = title { header { class: "split-pane-head", h3 { class: "m-0", "{title}" } } }
            div { class: "split-pane-body",
                div { class: "split-pane-side", {left} }
                div { class: "split-pane-side", {right} }
            }
        }
    }
}

/// Carousel 组件。
#[component]
pub fn Carousel(
    items: Vec<String>,
    active: usize,
    onchange: EventHandler<usize>,
    aria_label: Option<String>,
) -> Element {
    let len = items.len();
    let aria_label = aria_label.unwrap_or_else(|| "轮播".to_string());
    if len == 0 {
        return rsx! { div { class: "stitch-carousel empty-state", role: "region", aria_label, "暂无内容" } };
    }
    let current_index = active.min(len - 1);
    let previous_index = wrapping_index(current_index, len, -1);
    let next_index = wrapping_index(current_index, len, 1);
    let current = items[current_index].clone();
    rsx! {
        section { class: "stitch-carousel", role: "region", aria_label, aria_roledescription: "carousel", "data-component-id": "carousel-default", "data-component-type": "carousel", "data-component-variant": "default",
            button { class: "carousel-control", r#type: "button", aria_label: "上一项", onclick: move |_| onchange.call(previous_index), "‹" }
            div { class: "carousel-stage", aria_live: "polite", "{current}" }
            button { class: "carousel-control", r#type: "button", aria_label: "下一项", onclick: move |_| onchange.call(next_index), "›" }
            div { class: "carousel-indicators", role: "tablist", aria_label: "轮播指示器",
                {(0..len).map(|index| {
                    let selected = index == current_index;
                    rsx! { button { class: if selected { "selected" } else { "" }, r#type: "button", role: "tab", aria_selected: selected.to_string(), aria_label: format!("第 {} 项", index + 1), onclick: move |_| onchange.call(index) } }
                })}
            }
        }
    }
}

fn wrapping_index(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let len = len as isize;
    let current = current as isize;
    (current + delta).rem_euclid(len) as usize
}

/// Banner 组件。
#[component]
pub fn Banner(
    title: Option<String>,
    message: String,
    status: Option<String>,
    actions: Option<Element>,
    onclose: Option<EventHandler<MouseEvent>>,
) -> Element {
    let status = status.unwrap_or_else(|| "info".to_string());
    let icon = match status.as_str() {
        "success" => "check_circle",
        "warning" => "warning",
        "error" => "error",
        _ => "info",
    };
    rsx! {
        div { class: format!("stitch-banner banner-{status}"), role: "status", "data-component-id": format!("banner-{status}"), "data-component-type": "banner", "data-component-variant": status.clone(),
            span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" }
            div { class: "banner-body",
                if let Some(title) = title { strong { "{title}" } }
                p { class: "m-0", "{message}" }
            }
            if let Some(actions) = actions { div { class: "banner-actions", {actions} } }
            if let Some(onclose) = onclose { button { class: "btn-ghost", r#type: "button", aria_label: "关闭提示", onclick: move |evt| onclose.call(evt), "×" } }
        }
    }
}

/// NotificationCenter 组件。
#[component]
pub fn NotificationCenter(
    items: Vec<String>,
    unread_count: Option<u32>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onclear: Option<EventHandler<MouseEvent>>,
) -> Element {
    let unread_count = unread_count.unwrap_or(0);
    rsx! {
        section { class: "stitch-notification-center", "data-component-id": "notification-center-default", "data-component-type": "notification-center", "data-component-variant": "default",
            button { class: "notification-trigger", r#type: "button", aria_expanded: open.to_string(), aria_haspopup: "dialog", onclick: move |_| ontoggle.call(!open),
                span { class: "material-symbols-outlined", aria_hidden: "true", "notifications" }
                span { "通知" }
                if unread_count > 0 { span { class: "notification-count", aria_label: format!("{unread_count} 条未读"), "{unread_count}" } }
            }
            if open {
                div { class: "notification-panel", role: "dialog", aria_label: "通知中心",
                    header { class: "notification-head", strong { "通知" } if let Some(onclear) = onclear { button { class: "btn-ghost", r#type: "button", onclick: move |evt| onclear.call(evt), "清空" } } }
                    if items.is_empty() { p { class: "kpi-note", "暂无通知" } } else { ul { class: "notification-list", {items.iter().map(|item| rsx! { li { "{item}" } })} } }
                }
            }
        }
    }
}

/// Sidebar 组件。
#[component]
pub fn Sidebar(
    items: Vec<String>,
    active: String,
    title: Option<String>,
    onchange: EventHandler<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "导航".to_string());
    rsx! {
        aside { class: "stitch-sidebar", aria_label: title, "data-component-id": "sidebar-default", "data-component-type": "sidebar", "data-component-variant": "default",
            h3 { class: "m-0 font-headline text-title-md", "{title}" }
            ul { class: "sidebar-menu",
                {items.iter().map(|item| {
                    let value = item.clone();
                    let selected = active == *item;
                    rsx! { li { button { class: if selected { "menu-item active" } else { "menu-item" }, r#type: "button", aria_current: if selected { "page" } else { "" }, onclick: move |_| onchange.call(value.clone()), "{item}" } } }
                })}
            }
        }
    }
}

/// Navbar 组件。
#[component]
pub fn Navbar(
    brand: String,
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    actions: Option<Element>,
) -> Element {
    rsx! {
        nav { class: "stitch-navbar", aria_label: "主导航", "data-component-id": "navbar-default", "data-component-type": "navbar", "data-component-variant": "default",
            span { class: "wb-brand", span { class: "wb-logo", "{brand}" } }
            div { class: "navbar-items",
                {items.iter().map(|item| {
                    let value = item.clone();
                    let selected = active == *item;
                    rsx! { button { class: if selected { "navbar-link active" } else { "navbar-link" }, r#type: "button", aria_current: if selected { "page" } else { "" }, onclick: move |_| onchange.call(value.clone()), "{item}" } }
                })}
            }
            if let Some(actions) = actions { div { class: "navbar-actions", {actions} } }
        }
    }
}

/// BottomNav 组件。
#[component]
pub fn BottomNav(items: Vec<String>, active: String, onchange: EventHandler<String>) -> Element {
    rsx! {
        nav { class: "stitch-bottom-nav", aria_label: "底部导航", "data-component-id": "bottom-nav-default", "data-component-type": "bottom-nav", "data-component-variant": "default",
            {items.iter().map(|item| {
                let value = item.clone();
                let selected = active == *item;
                rsx! { button { class: if selected { "bottom-nav-item active" } else { "bottom-nav-item" }, r#type: "button", aria_current: if selected { "page" } else { "" }, onclick: move |_| onchange.call(value.clone()), "{item}" } }
            })}
        }
    }
}

/// Anchor 组件。
#[component]
pub fn Anchor(
    items: Vec<(String, String)>,
    active: Option<String>,
    aria_label: Option<String>,
) -> Element {
    let active = active.unwrap_or_default();
    let aria_label = aria_label.unwrap_or_else(|| "页面目录".to_string());
    rsx! {
        nav { class: "stitch-anchor", aria_label, "data-component-id": "anchor-default", "data-component-type": "anchor", "data-component-variant": "default",
            {items.iter().map(|(label, href)| {
                let selected = active == *href;
                rsx! { a { class: if selected { "anchor-link active" } else { "anchor-link" }, href: href, aria_current: if selected { "location" } else { "" }, "{label}" } }
            })}
        }
    }
}

/// AppShell 组件。
#[component]
pub fn AppShell(
    sidebar: Element,
    header: Element,
    children: Element,
    footer: Option<Element>,
) -> Element {
    rsx! {
        div { class: "stitch-app-shell", "data-component-id": "app-shell-default", "data-component-type": "app-shell", "data-component-variant": "default",
            aside { class: "app-shell-sidebar", {sidebar} }
            div { class: "app-shell-main",
                header { class: "app-shell-header", {header} }
                main { class: "app-shell-content", {children} }
                if let Some(footer) = footer { footer { class: "app-shell-footer", {footer} } }
            }
        }
    }
}

/// BackTop 组件。
#[component]
pub fn BackTop(label: Option<String>, onclick: EventHandler<MouseEvent>) -> Element {
    let label = label.unwrap_or_else(|| "返回顶部".to_string());
    rsx! {
        button { class: "stitch-back-top", r#type: "button", aria_label: label.as_str(), title: label.as_str(), onclick: move |evt| onclick.call(evt), "data-component-id": "back-top-default", "data-component-type": "back-top", "data-component-variant": "default", "↑" }
    }
}

/// FilterBar 组件。
#[component]
pub fn FilterBar(
    filters: Vec<String>,
    active: String,
    query: String,
    onchange: EventHandler<String>,
    oninput: EventHandler<String>,
) -> Element {
    rsx! {
        section { class: "stitch-filter-bar", "data-component-id": "filter-bar-default", "data-component-type": "filter-bar", "data-component-variant": "default",
            input { class: "field-input", r#type: "search", value: "{query}", placeholder: "搜索…", aria_label: "搜索", oninput: move |evt| oninput.call(evt.value()) }
            QuickFilterPills { items: filters, active, onchange }
        }
    }
}

/// QuickFilterPills 组件。
#[component]
pub fn QuickFilterPills(
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "stitch-quick-filter-pills", role: "group", aria_label: "快速筛选", "data-component-id": "quick-filter-pills-default", "data-component-type": "quick-filter-pills", "data-component-variant": "default",
            {items.iter().map(|item| {
                let value = item.clone();
                let selected = active == *item;
                rsx! { button { class: if selected { "quick-filter-pill active" } else { "quick-filter-pill" }, r#type: "button", aria_pressed: selected.to_string(), onclick: move |_| onchange.call(value.clone()), "{item}" } }
            })}
        }
    }
}

/// Terminal 组件。
#[component]
pub fn Terminal(lines: Vec<String>, title: Option<String>) -> Element {
    let title = title.unwrap_or_else(|| "terminal".to_string());
    rsx! {
        section { class: "stitch-terminal", aria_label: title, "data-component-id": "terminal-default", "data-component-type": "terminal", "data-component-variant": "default",
            header { class: "terminal-head", span { class: "mono", "{title}" } span { class: "badge", "shell" } }
            pre { class: "terminal terminal-lines", style: "white-space: pre-wrap; overflow-wrap: anywhere;", "{lines.join(\"\\n\")}" }
        }
    }
}

/// LogStream 组件。
#[component]
pub fn LogStream(lines: Vec<String>, title: Option<String>) -> Element {
    let title = title.unwrap_or_else(|| "日志".to_string());
    rsx! {
        section { class: "stitch-log-stream", aria_label: title, "data-component-id": "log-stream-default", "data-component-type": "log-stream", "data-component-variant": "default",
            header { class: "kpi-head", h3 { class: "m-0", "{title}" } span { class: "badge", "{lines.len()} lines" } }
            div { class: "log-stream-body", role: "log", aria_live: "polite",
                if lines.is_empty() {
                    p { class: "kpi-note", "暂无日志" }
                } else {
                    {lines.iter().enumerate().map(|(index, line)| {
                        rsx! { p { key: "{index}", class: "log-line", span { class: "log-index", "{index}" } span { "{line}" } } }
                    })}
                }
            }
        }
    }
}

/// ChatBubble 组件。
#[component]
pub fn ChatBubble(message: String, role: Option<String>, author: Option<String>) -> Element {
    let role = role.unwrap_or_else(|| "assistant".to_string());
    let user = role == "user";
    let class = if user {
        "stitch-chat-bubble user"
    } else {
        "stitch-chat-bubble assistant"
    };
    let component_id = if user {
        "chat-bubble-user"
    } else {
        "chat-bubble-assistant"
    };
    rsx! {
        article { class, "data-component-id": component_id, "data-component-type": "chat-bubble", "data-component-variant": if user { "user" } else { "assistant" },
            if let Some(author) = author { span { class: "kpi-note", "{author}" } }
            p { class: "chat-bubble-message", "{message}" }
        }
    }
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
                let name = (*name).clone();
                rsx! { Avatar { label: name } }
            })}
            if extra > 0 { span { class: "stitch-avatar avatar-extra", aria_label: format!("另有 {extra} 人"), "+{extra}" } }
        }
    }
}

/// MetricRing 组件。
#[component]
pub fn MetricRing(value: u32, max: Option<u32>, label: String) -> Element {
    let max = max.unwrap_or(100).max(1);
    let value = value.clamp(0, max);
    let percent = metric_ring_percent(value, max);
    let radius = 28.0_f32;
    let circumference = 2.0 * std::f32::consts::PI * radius;
    let dash_offset = circumference * (1.0 - percent / 100.0);
    let dash_array = circumference.to_string();
    let dash_offset = dash_offset.to_string();
    rsx! {
        div { class: "stitch-metric-ring", "data-component-id": "metric-ring-default", "data-component-type": "metric-ring", "data-component-variant": "default",
            svg { view_box: "0 0 72 72", width: "72", height: "72", role: "img", "aria-label": format!("{label} {percent:.0}%"),
                circle { cx: "36", cy: "36", r: "28", fill: "none", stroke: "var(--outline-variant)", stroke_width: "8" }
                circle { cx: "36", cy: "36", r: "28", fill: "none", stroke: "var(--primary)", stroke_width: "8", stroke_linecap: "round", stroke_dasharray: dash_array, stroke_dashoffset: dash_offset, transform: "rotate(-90 36 36)" }
                text { x: "36", y: "40", text_anchor: "middle", font_size: "13", fill: "currentColor", "{percent:.0}%" }
            }
            span { class: "field-label", "{label}" }
        }
    }
}

fn metric_ring_percent(value: u32, max: u32) -> f32 {
    let max = max.max(1);
    let value = value.clamp(0, max);
    value as f32 / max as f32 * 100.0
}

/// SyncStatus 组件。
#[component]
pub fn SyncStatus(label: String, status: Option<String>, detail: Option<String>) -> Element {
    let status = status.unwrap_or_else(|| "synced".to_string());
    let icon = match status.as_str() {
        "syncing" => "sync",
        "pending" => "schedule",
        "error" => "error",
        _ => "check_circle",
    };
    rsx! {
        div { class: format!("stitch-sync-status sync-{status}"), role: "status", "data-component-id": format!("sync-status-{status}"), "data-component-type": "sync-status", "data-component-variant": status.clone(),
            span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" }
            div { span { class: "field-label", "{label}" } if let Some(detail) = detail { p { class: "kpi-note m-0", "{detail}" } } }
        }
    }
}

/// ReleaseNotes 组件。
#[component]
pub fn ReleaseNotes(version: String, title: String, items: Vec<String>) -> Element {
    rsx! {
        article { class: "stitch-release-notes", "data-component-id": "release-notes-default", "data-component-type": "release-notes", "data-component-variant": "default",
            header { span { class: "badge", "{version}" } h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            ul { class: "release-notes-list", {items.iter().map(|item| rsx! { li { "{item}" } })} }
        }
    }
}

/// Popover 组件。
#[component]
pub fn Popover(
    label: String,
    children: Element,
    open: bool,
    ontoggle: EventHandler<bool>,
) -> Element {
    rsx! {
        div { class: "stitch-popover", "data-component-id": if open { "popover-dark" } else { "popover-default" }, "data-component-type": "popover", "data-component-variant": if open { "open" } else { "default" },
            button { r#type: "button", class: "stitch-popover-trigger", aria_expanded: open.to_string(), aria_haspopup: "dialog", onclick: move |_| ontoggle.call(!open), "{label}" }
            if open { div { class: "stitch-popover-panel", role: "dialog", aria_label: label.clone(), {children} } }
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
) -> Element {
    if !open {
        return rsx! {};
    }
    rsx! {
        div { class: "stitch-action-sheet", "data-component-id": "action-sheet-default", "data-component-type": "action-sheet", "data-component-variant": "default",
            div { class: "stitch-action-sheet-panel", role: "dialog", aria_modal: "true", aria_label: title,
                header { class: "action-sheet-title", "{title}" }
                {items.iter().map(|item| {
                    let value = item.clone();
                    rsx! { button { class: "action-sheet-item", r#type: "button", onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{item}" } }
                })}
                button { class: "action-sheet-cancel", r#type: "button", onclick: move |_| ontoggle.call(false), "取消" }
            }
        }
    }
}

/// FloatingActionButton 组件。
#[component]
pub fn FloatingActionButton(
    label: String,
    icon: Option<String>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let icon = icon.unwrap_or_else(|| "add".to_string());
    rsx! {
        button { class: "stitch-floating-action-button", r#type: "button", aria_label: label.as_str(), title: label.as_str(), onclick: move |evt| onclick.call(evt), "data-component-id": "fab-default", "data-component-type": "floating-action-button", "data-component-variant": "default",
            span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" }
        }
    }
}

/// FloatingToolbar 组件。
#[component]
pub fn FloatingToolbar(
    items: Vec<String>,
    title: Option<String>,
    onchoose: EventHandler<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "浮动工具栏".to_string());
    rsx! {
        div { class: "stitch-floating-toolbar", role: "toolbar", aria_label: title, "data-component-id": "floating-toolbar-default", "data-component-type": "floating-toolbar", "data-component-variant": "default",
            {items.iter().map(|item| {
                let value = item.clone();
                rsx! { button { r#type: "button", aria_label: item.as_str(), title: item.as_str(), onclick: move |_| onchoose.call(value.clone()), "{item}" } }
            })}
        }
    }
}

/// SplitButton 组件。
#[component]
pub fn SplitButton(
    label: String,
    menu_items: Vec<String>,
    open: bool,
    onclick: EventHandler<MouseEvent>,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "stitch-split-button", "data-component-id": if open { "split-button-dark" } else { "split-button-primary" }, "data-component-type": "split-button", "data-component-variant": if open { "open" } else { "default" },
            button { class: "split-button-main", r#type: "button", onclick: move |evt| onclick.call(evt), "{label}" }
            button { class: "split-button-toggle", r#type: "button", aria_label: "更多操作", aria_expanded: open.to_string(), aria_haspopup: "menu", onclick: move |_| ontoggle.call(!open), "▾" }
            if open {
                ul { class: "stitch-dropdown-menu", role: "menu",
                    {menu_items.iter().map(|item| {
                        let value = item.clone();
                        rsx! { li { button { r#type: "button", role: "menuitem", onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{item}" } } }
                    })}
                }
            }
        }
    }
}

/// ShortcutBar 组件。
#[component]
pub fn ShortcutBar(items: Vec<(String, String)>, aria_label: Option<String>) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "快捷键".to_string());
    rsx! {
        div { class: "stitch-shortcut-bar", aria_label, "data-component-id": "shortcut-bar-default", "data-component-type": "shortcut-bar", "data-component-variant": "default",
            {items.iter().map(|(keys, label)| {
                let keys = keys.split('+').map(|key| key.trim().to_string()).collect::<Vec<_>>();
                rsx! { span { class: "shortcut-item", Kbd { keys } span { "{label}" } } }
            })}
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
) -> Element {
    let placeholder = placeholder.unwrap_or_else(|| "输入指令…".to_string());
    let can_submit = !value.trim().is_empty() && !pending;
    let submit_value = value.clone();
    rsx! {
        form { class: "stitch-prompt-input", aria_label: "提示输入", "data-component-id": "prompt-input-default", "data-component-type": "prompt-input", "data-component-variant": "default",
            onsubmit: move |evt| { evt.prevent_default(); if can_submit { onsubmit.call(submit_value.clone()); } },
            textarea { class: "field-input", value: "{value}", placeholder, disabled: pending, aria_label: "提示", oninput: move |evt| oninput.call(evt.value()) }
            button { class: "btn-primary", r#type: "submit", disabled: !can_submit, aria_busy: pending.to_string(), if pending { "运行中…" } else { "发送" } }
        }
    }
}

/// Countdown 组件。
#[component]
pub fn Countdown(remaining_seconds: u64, label: Option<String>) -> Element {
    let label = label.unwrap_or_else(|| "倒计时".to_string());
    let (days, hours, minutes, seconds) = countdown_parts(remaining_seconds);
    rsx! {
        section { class: "stitch-countdown", aria_label: label, role: "timer", "data-component-id": "countdown-blocks", "data-component-type": "countdown", "data-component-variant": "default",
            p { class: "kpi-note m-0", "{label}" }
            div { class: "countdown-grid",
                span { class: "countdown-block", strong { "{days}" } small { "days" } }
                span { class: "countdown-block", strong { "{hours}" } small { "hours" } }
                span { class: "countdown-block", strong { "{minutes}" } small { "mins" } }
                span { class: "countdown-block", strong { "{seconds}" } small { "secs" } }
            }
        }
    }
}

fn countdown_parts(remaining_seconds: u64) -> (u64, u64, u64, u64) {
    let days = remaining_seconds / 86_400;
    let hours = remaining_seconds % 86_400 / 3_600;
    let minutes = remaining_seconds % 3_600 / 60;
    let seconds = remaining_seconds % 60;
    (days, hours, minutes, seconds)
}

/// Affix 组件。
#[component]
pub fn Affix(children: Element, sticky: Option<bool>, offset: Option<String>) -> Element {
    let sticky = sticky.unwrap_or(true);
    let offset = offset.unwrap_or_else(|| "0px".to_string());
    let class = if sticky {
        "stitch-affix sticky"
    } else {
        "stitch-affix"
    };
    let style = if sticky {
        format!("top: {offset};")
    } else {
        String::new()
    };
    rsx! { div { class, style, "data-component-id": if sticky { "affix-default" } else { "affix-dark" }, "data-component-type": "affix", "data-component-variant": if sticky { "sticky" } else { "static" }, {children} } }
}

/// EmptyPermission 组件。
#[component]
pub fn EmptyPermission(
    title: Option<String>,
    description: Option<String>,
    action_label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let title = title.unwrap_or_else(|| "暂无权限".to_string());
    let description = description.unwrap_or_else(|| "请联系管理员授权后继续。".to_string());
    rsx! {
        div { class: "stitch-empty-permission empty-state", "data-component-id": "empty-permission-default", "data-component-type": "empty-permission", "data-component-variant": "default",
            span { class: "material-symbols-outlined", aria_hidden: "true", "lock" }
            h3 { class: "m-0", "{title}" }
            p { class: "kpi-note", "{description}" }
            if let Some(action_label) = action_label { button { class: "btn-primary", r#type: "button", onclick: move |evt| { if let Some(onclick) = onclick { onclick.call(evt); } }, "{action_label}" } }
        }
    }
}

/// VerificationBadge 组件。
#[component]
pub fn VerificationBadge(label: String, status: Option<String>) -> Element {
    let status = status.unwrap_or_else(|| "verified".to_string());
    let icon = match status.as_str() {
        "pending" => "pending",
        "rejected" | "error" => "cancel",
        _ => "verified",
    };
    rsx! { span { class: format!("stitch-verification-badge verification-{status}"), "data-component-id": "verification-badge-default", "data-component-type": "verification-badge", "data-component-variant": status.clone(), span { class: "material-symbols-outlined", aria_hidden: "true", "{icon}" } span { "{label}" } } }
}

/// PricingCard 组件。
#[component]
pub fn PricingCard(
    title: String,
    price: String,
    period: Option<String>,
    description: Option<String>,
    features: Vec<String>,
    cta_label: Option<String>,
    featured: Option<bool>,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let featured = featured.unwrap_or(false);
    let cta_label = cta_label.unwrap_or_else(|| "选择套餐".to_string());
    let period = period.unwrap_or_else(|| "/ month".to_string());
    let class = if featured {
        "stitch-pricing-card featured"
    } else {
        "stitch-pricing-card"
    };
    rsx! {
        article { class, "data-component-id": if featured { "pricing-card-featured" } else { "pricing-card-default" }, "data-component-type": "pricing-card", "data-component-variant": if featured { "featured" } else { "default" },
            if featured { span { class: "badge", "推荐" } }
            h3 { class: "m-0 font-headline text-title-lg", "{title}" }
            if let Some(description) = description { p { class: "kpi-note", "{description}" } }
            div { class: "pricing-price", strong { "{price}" } span { class: "kpi-note", "{period}" } }
            ul { class: "pricing-features", {features.iter().map(|feature| rsx! { li { "{feature}" } })} }
            button { class: if featured { "btn-primary" } else { "btn-outline" }, r#type: "button", onclick: move |evt| { if let Some(onclick) = onclick { onclick.call(evt); } }, "{cta_label}" }
        }
    }
}

/// Watermark 组件。
#[component]
pub fn Watermark(children: Element, text: String, class: Option<String>) -> Element {
    let class = class.unwrap_or_default();
    let class = format!("stitch-watermark {class}");
    rsx! { div { class, "data-component-id": "watermark-default", "data-component-type": "watermark", "data-component-variant": "default", div { class: "watermark-content", {children} } span { class: "watermark-text", aria_hidden: "true", "{text}" } } }
}

/// ImagePreview 组件。
#[component]
pub fn ImagePreview(src: String, alt: String, open: bool, ontoggle: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "stitch-image-preview", "data-component-id": if open { "image-preview-dark" } else { "image-preview-default" }, "data-component-type": "image-preview", "data-component-variant": if open { "open" } else { "default" },
            button { class: "image-preview-trigger", r#type: "button", aria_label: format!("预览 {alt}"), onclick: move |_| ontoggle.call(true), img { src: src.clone(), alt: alt.clone() } }
            if open { div { class: "image-preview-overlay", role: "dialog", aria_modal: "true", aria_label: alt.clone(), onclick: move |_| ontoggle.call(false),
                button { class: "btn-ghost image-preview-close", r#type: "button", aria_label: "关闭预览", onclick: move |_| ontoggle.call(false), "×" }
                img { class: "image-preview-large", src: src.clone(), alt: alt.clone() }
            } }
        }
    }
}

/// DeviceFrameSwitcher 组件。
#[component]
pub fn DeviceFrameSwitcher(
    frames: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "设备框架".to_string());
    rsx! {
        div { class: "stitch-device-frame-switcher", role: "group", aria_label, "data-component-id": "device-frame-switcher-default", "data-component-type": "device-frame-switcher", "data-component-variant": "default",
            {frames.iter().map(|frame| { let value = frame.clone(); let selected = active == *frame; rsx! { button { class: if selected { "active" } else { "" }, r#type: "button", aria_pressed: selected.to_string(), onclick: move |_| onchange.call(value.clone()), "{frame}" } } })}
        }
    }
}

/// DiffViewer 组件。
#[component]
pub fn DiffViewer(old: String, new: String, filename: Option<String>) -> Element {
    let filename = filename.unwrap_or_else(|| "diff".to_string());
    let diff = unified_diff_lines(&old, &new);
    rsx! {
        section { class: "stitch-diff-viewer", aria_label: format!("{filename} diff"), "data-component-id": "diff-viewer-default", "data-component-type": "diff-viewer", "data-component-variant": "default",
            header { class: "diff-head", span { class: "mono", "{filename}" } span { class: "badge", "diff" } }
            pre { class: "diff-body",
                {diff.iter().map(|(kind, line)| {
                    let class = match kind.as_str() { "+" => "diff-add", "-" => "diff-remove", _ => "diff-context" };
                    rsx! { code { class, style: "white-space: pre-wrap; overflow-wrap: anywhere;", "{kind} {line}" } }
                })}
            }
        }
    }
}

fn unified_diff_lines(old: &str, new: &str) -> Vec<(String, String)> {
    let old_lines = old.lines().collect::<Vec<_>>();
    let new_lines = new.lines().collect::<Vec<_>>();
    let mut output = Vec::new();
    let mut old_index = 0;
    let mut new_index = 0;
    while old_index < old_lines.len() || new_index < new_lines.len() {
        if old_index < old_lines.len()
            && new_index < new_lines.len()
            && old_lines[old_index] == new_lines[new_index]
        {
            output.push((" ".to_string(), old_lines[old_index].to_string()));
            old_index += 1;
            new_index += 1;
        } else {
            if old_index < old_lines.len() {
                output.push(("-".to_string(), old_lines[old_index].to_string()));
                old_index += 1;
            }
            if new_index < new_lines.len() {
                output.push(("+".to_string(), new_lines[new_index].to_string()));
                new_index += 1;
            }
        }
    }
    output
}

/// ColorPicker 组件。
#[component]
pub fn ColorPicker(label: String, value: String, onchange: EventHandler<String>) -> Element {
    rsx! { label { class: "field stitch-color-picker", "data-component-id": "color-picker-default", "data-component-type": "color-picker", "data-component-variant": "default", span { class: "field-label", "{label}" } input { class: "color-picker-input", r#type: "color", value: "{value}", oninput: move |evt| onchange.call(evt.value()) } } }
}

/// AudioPlayer 组件。
#[component]
pub fn AudioPlayer(src: String, label: Option<String>) -> Element {
    let label = label.unwrap_or_else(|| "音频播放器".to_string());
    rsx! { section { class: "stitch-audio-player", aria_label: label, "data-component-id": "audio-player-default", "data-component-type": "audio-player", "data-component-variant": "default", span { class: "field-label", "{label}" } audio { src, controls: true, preload: "metadata" } } }
}

/// VideoPlayer 组件。
#[component]
pub fn VideoPlayer(src: String, title: Option<String>, poster: Option<String>) -> Element {
    let title = title.unwrap_or_else(|| "视频播放器".to_string());
    rsx! { section { class: "stitch-video-player", aria_label: title, "data-component-id": "video-player-default", "data-component-type": "video-player", "data-component-variant": "default", span { class: "field-label", "{title}" } video { src, poster, controls: true, preload: "metadata" } } }
}

/// Masonry 组件。
#[component]
pub fn Masonry(items: Vec<String>, columns: Option<usize>) -> Element {
    let columns = columns.unwrap_or(3).clamp(1, 6);
    let style = format!("column-count: {columns};");
    rsx! { div { class: "stitch-masonry", style, "data-component-id": "masonry-default", "data-component-type": "masonry", "data-component-variant": "default", {items.iter().map(|item| rsx! { article { class: "masonry-item", "{item}" } })} } }
}

/// Kanban 组件。
#[component]
pub fn Kanban(columns: Vec<(String, Vec<String>)>, title: Option<String>) -> Element {
    rsx! {
        section { class: "stitch-kanban", aria_label: title.as_deref().unwrap_or("Kanban"), "data-component-id": "kanban-default", "data-component-type": "kanban", "data-component-variant": "default",
            if let Some(title) = title.as_ref() { h3 { class: "m-0", "{title}" } }
            div { class: "kanban-board",
                {columns.iter().map(|(column_title, items)| rsx! { section { class: "kanban-column", h4 { class: "m-0", "{column_title}" } if items.is_empty() { p { class: "kpi-note", "暂无卡片" } } else { div { class: "kanban-cards", {items.iter().map(|item| rsx! { article { class: "kanban-card", "{item}" } })} } } } })}
            }
        }
    }
}

#[derive(Clone, PartialEq)]
/// TreeNode 数据类型。
pub struct TreeNode {
    pub label: String,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    /// 创建新实例。
    pub fn new(label: impl Into<String>, children: Vec<TreeNode>) -> Self {
        Self {
            label: label.into(),
            children,
        }
    }
}

/// TreeView 组件。
#[component]
pub fn TreeView(
    items: Vec<TreeNode>,
    active: Option<String>,
    onchange: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let active = active.unwrap_or_default();
    let aria_label = aria_label.unwrap_or_else(|| "树视图".to_string());
    rsx! { nav { class: "stitch-tree-view", aria_label, "data-component-id": "tree-view-default", "data-component-type": "tree-view", "data-component-variant": "default", ul { class: "tree-root", {items.iter().map(|node| render_tree_node(node, &active, onchange))} } } }
}

fn render_tree_node(node: &TreeNode, active: &str, onchange: EventHandler<String>) -> Element {
    let value = node.label.clone();
    let selected = active == node.label;
    let has_children = !node.children.is_empty();
    let active = active.to_string();
    rsx! { li { button { class: if selected { "tree-node active" } else { "tree-node" }, r#type: "button", aria_expanded: if has_children { selected.to_string() } else { "" }, aria_current: if selected { "true" } else { "" }, onclick: move |_| onchange.call(value.clone()), "{node.label}" } if has_children { ul { {node.children.iter().map(|child| render_tree_node(child, &active, onchange))} } } } }
}

/// Heatmap 组件。
#[component]
pub fn Heatmap(
    values: Vec<u32>,
    columns: Option<usize>,
    max: Option<u32>,
    label: Option<String>,
) -> Element {
    let columns = columns.unwrap_or(7).clamp(1, 24);
    let max = max
        .unwrap_or_else(|| values.iter().copied().max().unwrap_or(1))
        .max(1);
    let label = label.unwrap_or_else(|| "热力图".to_string());
    let style = format!("grid-template-columns: repeat({columns}, minmax(0, 1fr));");
    rsx! { div { class: "stitch-heatmap", style, role: "img", aria_label: label, "data-component-id": "heatmap-default", "data-component-type": "heatmap", "data-component-variant": "default",
        {values.iter().enumerate().map(|(index, value)| { let level = heatmap_level(*value, max); rsx! { span { class: format!("heatmap-cell heatmap-level-{level}"), key: "{index}", title: format!("{value}"), aria_label: format!("{value} / {max}") } } })}
    } }
}

fn heatmap_level(value: u32, max: u32) -> u32 {
    let max = max.max(1);
    let value = value.clamp(0, max);
    value * 4 / max
}

/// Transfer 组件。
#[component]
pub fn Transfer(
    left: Vec<String>,
    right: Vec<String>,
    onmove_left: EventHandler<String>,
    onmove_right: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "穿梭框".to_string());
    rsx! { section { class: "stitch-transfer", aria_label, "data-component-id": "transfer-default", "data-component-type": "transfer", "data-component-variant": "default",
        div { class: "transfer-pane", h4 { "可选" } if left.is_empty() { p { class: "kpi-note", "暂无数据" } } else { ul { {left.iter().map(|item| { let value = item.clone(); rsx! { li { span { "{item}" } button { r#type: "button", aria_label: format!("移动 {item} 到右侧"), onclick: move |_| onmove_right.call(value.clone()), "→" } } } })} } } }
        div { class: "transfer-pane", h4 { "已选" } if right.is_empty() { p { class: "kpi-note", "暂无数据" } } else { ul { {right.iter().map(|item| { let value = item.clone(); rsx! { li { span { "{item}" } button { r#type: "button", aria_label: format!("移动 {item} 到左侧"), onclick: move |_| onmove_left.call(value.clone()), "←" } } } })} } } }
    } }
}

/// CreditCardInput 组件。
#[component]
pub fn CreditCardInput(label: String, value: String, onchange: EventHandler<String>) -> Element {
    let brand = credit_card_brand(&value);
    rsx! { label { class: "field stitch-credit-card-input", "data-component-id": "credit-card-input-default", "data-component-type": "credit-card-input", "data-component-variant": brand.to_lowercase(), span { class: "field-label", "{label}" } div { class: "credit-card-input-wrap", input { class: "field-input", r#type: "text", value: "{value}", placeholder: "4242 4242 4242 4242", inputmode: "numeric", autocomplete: "cc-number", oninput: move |evt| onchange.call(evt.value()) } span { class: "badge", "{brand}" } } } }
}

fn credit_card_brand(value: &str) -> &'static str {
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
    rsx! { section { class: "stitch-cron-picker", "data-component-id": "cron-picker-default", "data-component-type": "cron-picker", "data-component-variant": "default", span { class: "field-label", "{aria_label}" } input { class: "field-input mono", value: "{value}", aria_label, placeholder: "* * * * *", oninput: move |evt| onchange.call(evt.value()) } div { class: "cron-presets", {presets.iter().map(|preset| { let value = (*preset).to_string(); rsx! { button { class: if value == *preset { "active" } else { "" }, r#type: "button", onclick: move |_| onchange.call(value.clone()), "{preset}" } } })} } } }
}

/// EnvEditor 组件。
#[component]
pub fn EnvEditor(
    items: Vec<(String, String)>,
    onchange: EventHandler<Vec<(String, String)>>,
) -> Element {
    rsx! { section { class: "stitch-env-editor", aria_label: "环境变量", "data-component-id": "env-editor-default", "data-component-type": "env-editor", "data-component-variant": "default",
        {items.iter().enumerate().map(|(index, (key, value))| { let items_for_key = items.clone(); let items_for_value = items.clone(); let items_for_remove = items.clone(); rsx! { div { class: "env-editor-row", key: "{index}",
            input { class: "field-input mono", value: key, placeholder: "KEY", aria_label: "环境变量名", oninput: move |evt| { let mut next = items_for_key.clone(); next[index].0 = evt.value(); onchange.call(next); } }
            input { class: "field-input mono", value: value, placeholder: "value", aria_label: "环境变量值", oninput: move |evt| { let mut next = items_for_value.clone(); next[index].1 = evt.value(); onchange.call(next); } }
            button { r#type: "button", aria_label: "删除环境变量", onclick: move |_| { let mut next = items_for_remove.clone(); if index < next.len() { next.remove(index); } onchange.call(next); }, "×" }
        } } })}
        button { class: "btn-outline", r#type: "button", onclick: { let items = items.clone(); move |_| { let mut next = items.clone(); next.push((String::new(), String::new())); onchange.call(next); } }, "添加变量" }
    } }
}

/// JsonViewer 组件。
#[component]
pub fn JsonViewer(value: String, title: Option<String>, max_height: Option<String>) -> Element {
    let title = title.unwrap_or_else(|| "JSON".to_string());
    let style = max_height
        .map(|height| format!("max-height: {height}; overflow:auto;"))
        .unwrap_or_default();
    rsx! { section { class: "stitch-json-viewer", aria_label: title, "data-component-id": "json-viewer-default", "data-component-type": "json-viewer", "data-component-variant": "default", header { class: "kpi-head", span { class: "mono", "{title}" } span { class: "badge", "json" } } pre { class: "code-block json-viewer-pre", style, code { "{value}" } } } }
}

#[derive(Clone, PartialEq)]
/// MarkdownBlock 数据类型。
pub enum MarkdownBlock {
    Heading(u8, String),
    Paragraph(String),
    Bullet(String),
    Code(String),
}

/// MarkdownPreview 组件。
#[component]
pub fn MarkdownPreview(value: String, title: Option<String>) -> Element {
    let blocks = markdown_blocks(&value);
    rsx! { article { class: "stitch-markdown-preview", aria_label: title.as_deref().unwrap_or("Markdown Preview"), "data-component-id": "markdown-preview-default", "data-component-type": "markdown-preview", "data-component-variant": "default",
        if let Some(title) = title.as_ref() { h3 { class: "m-0", "{title}" } }
        {blocks.iter().map(|block| match block {
            MarkdownBlock::Heading(level, text) => rsx! { h4 { class: format!("markdown-heading-{level}"), "{text}" } },
            MarkdownBlock::Paragraph(text) => rsx! { p { "{text}" } },
            MarkdownBlock::Bullet(text) => rsx! { ul { li { "{text}" } } },
            MarkdownBlock::Code(code) => rsx! { pre { class: "code-block", code { "{code}" } } },
        })}
    } }
}

fn markdown_blocks(value: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut code = Vec::new();
    for line in value.lines() {
        if line.trim_start().starts_with("```") {
            if in_code {
                blocks.push(MarkdownBlock::Code(code.join("\n")));
                code.clear();
            }
            in_code = !in_code;
            continue;
        }
        if in_code {
            code.push(line.to_string());
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("### ") {
            blocks.push(MarkdownBlock::Heading(3, heading.to_string()));
        } else if let Some(heading) = trimmed.strip_prefix("## ") {
            blocks.push(MarkdownBlock::Heading(2, heading.to_string()));
        } else if let Some(heading) = trimmed.strip_prefix("# ") {
            blocks.push(MarkdownBlock::Heading(1, heading.to_string()));
        } else if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            blocks.push(MarkdownBlock::Bullet(item.to_string()));
        } else {
            blocks.push(MarkdownBlock::Paragraph(trimmed.to_string()));
        }
    }
    if in_code && !code.is_empty() {
        blocks.push(MarkdownBlock::Code(code.join("\n")));
    }
    blocks
}

/// PermissionMatrix 组件。
#[component]
pub fn PermissionMatrix(
    roles: Vec<String>,
    permissions: Vec<String>,
    grants: Vec<String>,
    ontoggle: EventHandler<String>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "权限矩阵".to_string());
    rsx! {
        section { class: "stitch-permission-matrix", aria_label, "data-component-id": "permission-matrix-default", "data-component-type": "permission-matrix", "data-component-variant": "default",
            table { class: "permission-matrix-table",
                thead { tr { th { "权限" } {roles.iter().map(|role| rsx! { th { "{role}" } })} } }
                tbody {
                    {permissions.iter().map(|permission| {
                        rsx! { tr {
                            td { class: "mono", "{permission}" }
                            {roles.iter().map(|role| {
                                let key = format!("{role}:{permission}");
                                let checked = grants.contains(&key);
                                let event_key = key.clone();
                                rsx! { td { input { r#type: "checkbox", checked, aria_label: key.clone(), onchange: move |_| ontoggle.call(event_key.clone()) } } }
                            })}
                        } }
                    })}
                }
            }
        }
    }
}

/// PullToRefresh 组件。
#[component]
pub fn PullToRefresh(
    children: Element,
    refreshing: bool,
    onrefresh: EventHandler<MouseEvent>,
) -> Element {
    rsx! { section { class: "stitch-pull-to-refresh", aria_busy: refreshing.to_string(), "data-component-id": if refreshing { "pull-to-refresh-loading" } else { "pull-to-refresh-default" }, "data-component-type": "pull-to-refresh", "data-component-variant": if refreshing { "loading" } else { "default" }, button { class: "pull-refresh-button", r#type: "button", disabled: refreshing, onclick: move |evt| onrefresh.call(evt), if refreshing { "刷新中…" } else { "下拉刷新 / 点击刷新" } } div { class: "pull-refresh-content", {children} } } }
}

/// SwipeAction 组件。
#[component]
pub fn SwipeAction(
    content: String,
    actions: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
) -> Element {
    rsx! { div { class: if open { "stitch-swipe-action open" } else { "stitch-swipe-action" }, "data-component-id": if open { "swipe-action-dark" } else { "swipe-action-default" }, "data-component-type": "swipe-action", "data-component-variant": if open { "open" } else { "default" }, button { class: "swipe-action-content", r#type: "button", onclick: move |_| ontoggle.call(!open), "{content}" } if open { div { class: "swipe-action-actions", {actions.iter().map(|action| { let value = action.clone(); rsx! { button { r#type: "button", onclick: move |_| { onchoose.call(value.clone()); ontoggle.call(false); }, "{action}" } } })} } } } }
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
    rsx! { section { class: "stitch-address-picker", "data-component-id": "address-picker-default", "data-component-type": "address-picker", "data-component-variant": "default", span { class: "field-label", "{label}" } input { class: "field-input", value: "{value}", placeholder: "详细地址", oninput: move |evt| onchange.call(evt.value()) } if !regions.is_empty() { div { class: "address-picker-regions", {regions.iter().map(|region| { let value = region.clone(); rsx! { button { r#type: "button", onclick: move |_| onchange.call(value.clone()), "{region}" } } })} } } } }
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
        .map(|(_, children)| children.clone())
        .unwrap_or_default();
    rsx! { section { class: "stitch-cascade-select", "data-component-id": "cascade-select-default", "data-component-type": "cascade-select", "data-component-variant": "default",
        label { class: "field", span { class: "field-label", "一级" } select { class: "field-input", value: "{value_primary}", onchange: move |evt| { onchange_primary.call(evt.value()); onchange_secondary.call(String::new()); }, {options.iter().map(|(name, _)| rsx! { option { value: name, "{name}" } })} } }
        label { class: "field", span { class: "field-label", "二级" } select { class: "field-input", value: "{value_secondary}", onchange: move |evt| onchange_secondary.call(evt.value()), option { value: "", "请选择" } {secondary_options.iter().map(|name| rsx! { option { value: name, "{name}" } })} } }
    } }
}

#[derive(Clone, PartialEq)]
/// CropRect 数据类型。
pub struct CropRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl CropRect {
    /// 创建新实例。
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Cropper 组件。
#[component]
pub fn Cropper(
    src: String,
    alt: Option<String>,
    value: CropRect,
    onchange: EventHandler<CropRect>,
) -> Element {
    let alt = alt.unwrap_or_else(|| "待裁剪图片".to_string());
    rsx! { section { class: "stitch-cropper", aria_label: "图片裁剪", "data-component-id": "cropper-default", "data-component-type": "cropper", "data-component-variant": "default",
        div { class: "cropper-preview", img { src, alt } div { class: "cropper-selection", style: format!("left:{}%;top:{}%;width:{}%;height:{}%;", value.x, value.y, value.width, value.height) } }
        div { class: "cropper-controls",
            {["x", "y", "width", "height"].iter().map(|field| {
                let field = (*field).to_string();
                let value = value.clone();
                let initial = match field.as_str() { "x" => value.x.to_string(), "y" => value.y.to_string(), "width" => value.width.to_string(), _ => value.height.to_string() };
                rsx! { label { span { "{field}" } input { r#type: "number", min: "0", max: "100", value: initial, oninput: move |evt| { let Ok(v) = evt.value().parse::<f32>() else { return; }; let mut next = value.clone(); match field.as_str() { "x" => next.x = v, "y" => next.y = v, "width" => next.width = v, _ => next.height = v } onchange.call(next); } } } }
            })}
        }
    } }
}

/// InfiniteScroll 组件。
#[component]
pub fn InfiniteScroll(
    items: Vec<String>,
    loading: bool,
    has_more: bool,
    onloadmore: EventHandler<MouseEvent>,
    aria_label: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "无限滚动".to_string());
    rsx! { section { class: "stitch-infinite-scroll", aria_label, "data-component-id": if loading { "infinite-scroll-loading" } else { "infinite-scroll-default" }, "data-component-type": "infinite-scroll", "data-component-variant": if loading { "loading" } else { "default" }, div { class: "infinite-scroll-list", {items.iter().map(|item| rsx! { p { "{item}" } })} } if loading { p { class: "kpi-note", "加载中…" } } else if has_more { button { class: "btn-outline", r#type: "button", onclick: move |evt| onloadmore.call(evt), "加载更多" } } else { p { class: "kpi-note", "已到底部" } } } }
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
    rsx! { div { class: "stitch-mention", "data-component-id": "mention-default", "data-component-type": "mention", "data-component-variant": "default", input { class: "field-input", value: "{value}", placeholder: "输入 @ 提及…", oninput: move |evt| { let value = evt.value(); let mentioned = value.contains('@'); oninput.call(value); ontoggle.call(mentioned); } } if open { ul { class: "stitch-dropdown-menu", role: "listbox", if visible.is_empty() { li { class: "kpi-note", "无匹配" } } else { {visible.iter().map(|item| { let name = item.clone(); rsx! { li { button { r#type: "button", role: "option", onclick: move |_| { onchoose.call(name.clone()); ontoggle.call(false); }, "@{item}" } } } })} } } } } }
}

/// RichTextEditor 组件。
#[component]
pub fn RichTextEditor(
    value: String,
    onchange: EventHandler<String>,
    placeholder: Option<String>,
) -> Element {
    let placeholder = placeholder.unwrap_or_else(|| "输入富文本…".to_string());
    let value_for_bold = value.clone();
    let value_for_italic = value.clone();
    let value_for_list = value.clone();
    rsx! { section { class: "stitch-rich-text-editor", "data-component-id": "rich-text-editor-default", "data-component-type": "rich-text-editor", "data-component-variant": "default", div { class: "rich-text-toolbar", role: "toolbar", aria_label: "格式化",
        button { r#type: "button", aria_label: "加粗", onclick: move |_| { let next = if value_for_bold.is_empty() { "**粗体**".to_string() } else { format!("{value_for_bold}**粗体**") }; onchange.call(next); }, "B" }
        button { r#type: "button", aria_label: "斜体", onclick: move |_| { let next = if value_for_italic.is_empty() { "_斜体_".to_string() } else { format!("{value_for_italic}_斜体_") }; onchange.call(next); }, "I" }
        button { r#type: "button", aria_label: "列表", onclick: move |_| { let next = if value_for_list.is_empty() { "\n- 列表项".to_string() } else { format!("{value_for_list}\n- 列表项") }; onchange.call(next); }, "List" }
    } textarea { class: "field-input rich-text-area", value: "{value}", placeholder, oninput: move |evt| onchange.call(evt.value()) } } }
}

/// 签名画布。
///
/// `label` 为可选标题；`onclear` 在清空时触发。
/// 清空会 remount canvas；绘制状态由外部 renderer / 调用方管理。
#[component]
pub fn Signature(label: Option<String>, onclear: Option<EventHandler<MouseEvent>>) -> Element {
    let label = label.unwrap_or_else(|| "签名".to_string());
    let mut clear_epoch = use_signal(|| 0_u32);
    rsx! { section { class: "stitch-signature", aria_label: label.clone(), "data-component-id": "signature-default", "data-component-type": "signature", "data-component-variant": "default",
        span { class: "field-label", "{label}" }
        for _ in 0..1 {
            canvas { key: "{clear_epoch()}", class: "signature-canvas", id: "stitch-signature", width: "320", height: "120" }
        }
        button { class: "btn-outline", r#type: "button", onclick: move |evt| {
            clear_epoch.set(clear_epoch() + 1);
            if let Some(onclear) = onclear { onclear.call(evt); }
        }, "清空" }
    } }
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
) -> Element {
    if !open || steps.is_empty() {
        return rsx! {};
    }
    let current = current.min(steps.len() - 1);
    let at_end = current + 1 >= steps.len();
    rsx! { div { class: "stitch-tour", role: "dialog", aria_modal: "true", aria_label: "产品引导", "data-component-id": "tour-default", "data-component-type": "tour", "data-component-variant": "default", span { class: "badge", "{current + 1} / {steps.len()}" } p { class: "tour-message", "{steps[current]}" } div { class: "tour-actions", button { class: "btn-outline", r#type: "button", disabled: current == 0, onclick: move |_| onchange.call(current.saturating_sub(1)), "上一步" } if at_end { button { class: "btn-primary", r#type: "button", onclick: move |evt| { if let Some(onfinish) = onfinish { onfinish.call(evt); } ontoggle.call(false); }, "完成" } } else { button { class: "btn-primary", r#type: "button", onclick: move |_| onchange.call(current + 1), "下一步" } } } } }
}

/// VirtualList 组件。
#[component]
pub fn VirtualList(
    items: Vec<String>,
    item_height: Option<u32>,
    height: Option<u32>,
    scroll_top: Option<u32>,
    aria_label: Option<String>,
) -> Element {
    let item_height = item_height.unwrap_or(32).max(1);
    let height = height.unwrap_or(320).max(item_height);
    let scroll_top = scroll_top.unwrap_or(0);
    let len = items.len();
    let start = ((scroll_top / item_height) as usize).min(len.saturating_sub(1));
    let visible_count = ((height / item_height) as usize + 2).max(1);
    let end = (start + visible_count).min(len);
    let top_padding = start as u32 * item_height;
    let bottom_padding = len.saturating_sub(end) as u32 * item_height;
    let aria_label = aria_label.unwrap_or_else(|| "虚拟列表".to_string());
    rsx! { div { class: "stitch-virtual-list", aria_label, "data-component-id": "virtual-list-default", "data-component-type": "virtual-list", "data-component-variant": "default", style: format!("height:{height}px;overflow:auto;"), div { style: format!("height:{top_padding}px;") } {items[start..end].iter().enumerate().map(|(offset, item)| { let index = start + offset; rsx! { div { class: "virtual-list-item", key: "{index}", style: format!("height:{item_height}px;"), "{item}" } } })} div { style: format!("height:{bottom_padding}px;") } } }
}

/// QR 码。
///
/// `value` 为要编码的文本 / URL；`size` 为边长（clamp 64..512，默认 160）；
/// `aria_label` 为可访问名称。SVG 由 `qrcode` 本地生成，不接收用户 raw HTML。
#[component]
pub fn QrCode(value: String, size: Option<u32>, aria_label: Option<String>) -> Element {
    let size = size.unwrap_or(160).clamp(64, 512);
    let aria_label = aria_label.unwrap_or_else(|| format!("QR code for {value}"));
    let svg = qrcode::QrCode::new(value.as_bytes())
        .ok()
        .map(|code| {
            code.render::<qrcode::render::svg::Color>()
                .min_dimensions(size, size)
                .max_dimensions(size, size)
                .build()
        })
        .unwrap_or_default();
    let size_attr = size.to_string();
    rsx! { div { class: "stitch-qr-code", aria_label, role: "img", width: size_attr.clone(), height: size_attr, "data-component-id": "qr-code-default", "data-component-type": "qr-code", "data-component-variant": "default", if svg.is_empty() { span { class: "kpi-note", "无法生成 QR" } } else { div { class: "qr-code-svg", dangerous_inner_html: svg } } } }
}

#[cfg(test)]
mod tests {
    use super::button_variant_class;
    use super::MarkdownBlock;
    use super::{
        apply_bounds, countdown_parts, credit_card_brand, days_in_month, heatmap_level,
        is_leap_year, markdown_blocks, metric_ring_percent, pagination_items,
        password_strength_score, replace_otp_character, shift_month, sparkline_points,
        unified_diff_lines, weekday, wrapping_index,
    };

    #[test]
    fn button_variants_map_to_stitch_classes_and_disabled() {
        assert!(button_variant_class("primary", false).contains("bg-light-primary"));
        assert!(
            button_variant_class("secondary", false).contains("bg-light-surface-container-lowest")
        );
        assert!(button_variant_class("icon", false).contains("w-9 h-9"));
        assert!(button_variant_class("with-icon", false).contains("bg-light-secondary"));
        assert!(button_variant_class("primary", true).contains("cursor-not-allowed"));
    }

    #[test]
    fn credit_card_brand_detects_common_networks() {
        assert_eq!(credit_card_brand("4242 4242 4242 4242"), "Visa");
        assert_eq!(credit_card_brand("3411"), "Amex");
        assert_eq!(credit_card_brand("5100"), "Mastercard");
        assert_eq!(credit_card_brand("6011"), "Discover");
        assert_eq!(credit_card_brand("9999"), "Card");
    }

    #[test]
    fn markdown_blocks_render_safe_block_subset() {
        let blocks = markdown_blocks("# Title\n\n- item\n\n```\ncode\n```\nparagraph");
        assert!(blocks.contains(&MarkdownBlock::Heading(1, "Title".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Bullet("item".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Code("code".to_string())));
        assert!(blocks.contains(&MarkdownBlock::Paragraph("paragraph".to_string())));
    }

    #[test]
    fn heatmap_level_scales_and_clamps() {
        assert_eq!(heatmap_level(0, 100), 0);
        assert_eq!(heatmap_level(50, 100), 2);
        assert_eq!(heatmap_level(100, 100), 4);
        assert_eq!(heatmap_level(120, 100), 4);
    }

    #[test]
    fn unified_diff_lines_marks_context_add_and_remove() {
        let diff = unified_diff_lines("a\nb\nc", "a\nx\nc");
        assert_eq!(diff[0], (" ".to_string(), "a".to_string()));
        assert!(diff.contains(&("-".to_string(), "b".to_string())));
        assert!(diff.contains(&("+".to_string(), "x".to_string())));
        assert_eq!(
            diff.last().cloned(),
            Some((" ".to_string(), "c".to_string()))
        );
    }

    #[test]
    fn countdown_parts_decomposes_seconds() {
        assert_eq!(countdown_parts(0), (0, 0, 0, 0));
        assert_eq!(countdown_parts(59), (0, 0, 0, 59));
        assert_eq!(countdown_parts(60), (0, 0, 1, 0));
        assert_eq!(countdown_parts(90_061), (1, 1, 1, 1));
    }

    #[test]
    fn metric_ring_percent_clamps_and_scales() {
        assert_eq!(metric_ring_percent(0, 100), 0.0);
        assert_eq!(metric_ring_percent(50, 100), 50.0);
        assert_eq!(metric_ring_percent(120, 100), 100.0);
        assert_eq!(metric_ring_percent(1, 0), 100.0);
    }

    #[test]
    fn carousel_wrapping_index_handles_both_directions() {
        assert_eq!(wrapping_index(0, 3, -1), 2);
        assert_eq!(wrapping_index(2, 3, 1), 0);
        assert_eq!(wrapping_index(1, 3, 1), 2);
        assert_eq!(wrapping_index(0, 0, 1), 0);
    }

    #[test]
    fn number_input_bounds_are_applied() {
        assert_eq!(apply_bounds(8, Some(1), Some(12)), 8);
        assert_eq!(apply_bounds(-4, Some(1), Some(12)), 1);
        assert_eq!(apply_bounds(99, Some(1), Some(12)), 12);
        assert_eq!(apply_bounds(99, None, None), 99);
    }

    #[test]
    fn otp_character_replacement_keeps_slots_stable() {
        assert_eq!(replace_otp_character("", 0, "1"), "1");
        assert_eq!(replace_otp_character("12", 1, "9"), "19");
        assert_eq!(replace_otp_character("1234", 1, ""), "1 34");
        assert_eq!(replace_otp_character("1234", 0, ""), " 234");
        assert_eq!(replace_otp_character("1234", 3, ""), "123");
    }

    #[test]
    fn password_strength_score_tracks_requirements() {
        assert_eq!(password_strength_score("", 8), 0);
        assert_eq!(password_strength_score("short", 8), 1);
        assert!(password_strength_score("password1", 8) > 1);
        assert_eq!(password_strength_score("Abcdefghijk1!", 8), 4);
    }

    #[test]
    fn sparkline_points_scale_min_max_and_flat_series() {
        assert_eq!(sparkline_points(&[], 100.0, 20.0), "");
        let points = sparkline_points(&[1.0, 2.0, 3.0], 100.0, 20.0);
        assert!(points.starts_with("0.00,20.00"), "{points}");
        assert!(points.ends_with("100.00,0.00"), "{points}");
        assert!(points.contains("50.00,10.00"), "{points}");
        let flat = sparkline_points(&[5.0, 5.0], 10.0, 10.0);
        assert!(flat.contains("0.00,5.00"), "{flat}");
    }

    #[test]
    fn pagination_items_preserves_edges_current_and_ellipsis() {
        assert_eq!(
            pagination_items(1, 5, 4),
            vec![Some(1), Some(2), Some(3), None, Some(5)]
        );
        assert_eq!(
            pagination_items(1, 5, 5),
            (1..=5).map(Some).collect::<Vec<_>>()
        );
        assert!(pagination_items(50, 100, 5).contains(&Some(50)));
        assert!(pagination_items(50, 100, 5).contains(&Some(1)));
        assert!(pagination_items(50, 100, 5).contains(&Some(100)));
        assert!(pagination_items(50, 100, 5).contains(&None));
    }

    #[test]
    fn calendar_month_and_weekday_math() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2100));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(weekday(2026, 12, 8), 2); // Tuesday
        assert_eq!(shift_month("2026-01", -1), "2025-12");
        assert_eq!(shift_month("2026-12", 1), "2027-01");
    }
}
