//! Stitch 原语 — 数据展示域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;

/// Table 组件。
#[component]
pub fn Table(
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    caption: Option<String>,
    empty_message: Option<String>,
    class: Option<String>,
    variant: Option<String>,
    density: Option<String>,
    id: Option<String>,
    selected_rows: Option<Vec<usize>>,
    ontoggle_row: Option<EventHandler<usize>>,
    ontoggle_all: Option<EventHandler<bool>>,
    sorted_column: Option<String>,
    sort_direction: Option<String>,
    onsort: Option<EventHandler<String>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let mut rendered_class = "stitch-table".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let rendered_variant = variant.unwrap_or_else(|| "standard".to_string());
    let rendered_density = match density.as_deref() {
        Some("compact") => "compact",
        _ => "comfortable",
    };
    if rendered_density == "compact" {
        rendered_class.push_str(" stitch-table-compact");
    }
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
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if rendered_variant == "sortable-selectable" {
            "table-sortable-selectable".to_string()
        } else {
            "table-standard".to_string()
        }
    });
    let variant_attr = if disabled {
        format!("{rendered_variant}-disabled")
    } else {
        rendered_variant
    };
    rsx! {
        table {
            class: rendered_class,
            id,
            "data-component-id": resolved_component_id,
            "data-component-type": "table",
            "data-component-variant": variant_attr,
            "data-component-density": rendered_density,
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
                                disabled: is_empty || disabled,
                                onchange: move |evt| {
                                    if disabled || is_empty {
                                        return;
                                    }
                                    if let Some(ontoggle_all) = ontoggle_all { ontoggle_all.call(evt.checked()); }
                                },
                            }
                        }
                    }
                    {headers.iter().map(|h| {
                        let event_header = shared_str(h);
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
                                        disabled,
                                        onclick: move |_| {
                                            if disabled {
                                                return;
                                            }
                                            if let Some(onsort) = onsort { onsort.call(event_header.to_string()); }
                                        },
                                        span { "{h}" }
                                        {Icon(icon, "material-symbols-outlined")}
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
                                            disabled,
                                            onchange: move |_| {
                                                if disabled {
                                                    return;
                                                }
                                                if let Some(ontoggle_row) = ontoggle_row { ontoggle_row.call(row_index); }
                                            },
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

/// Descriptions 组件。
#[component]
pub fn Descriptions(
    items: Vec<(String, String)>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "descriptions-default".to_string());
    rsx! {
        section { class: "stitch-descriptions", "data-component-id": resolved_component_id, "data-component-type": "descriptions", "data-component-variant": "default",
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            dl { class: "descriptions-grid",
                {items.iter().map(|(key, value)| rsx! { div { class: "description-item", dt { "{key}" } dd { "{value}" } } })}
            }
        }
    }
}

/// KeyValue 组件。
#[component]
pub fn KeyValue(
    items: Vec<(String, String)>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "key-value-default".to_string());
    rsx! {
        section { class: "stitch-key-value", "data-component-id": resolved_component_id, "data-component-type": "key-value", "data-component-variant": "default",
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
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "stat-card-default".to_string());
    rsx! {
        article { class: "stitch-stat-card", "data-component-id": resolved_component_id, "data-component-type": "stat-card", "data-component-variant": "default",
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
    component_id: Option<String>,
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
    let resolved_component_id = component_id.unwrap_or_else(|| format!("statistic-trend-{trend}"));
    rsx! {
        article { class: format!("stitch-statistic-trend trend-{trend}"), "data-component-id": resolved_component_id, "data-component-type": "statistic-trend", "data-component-variant": trend,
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
    component_id: Option<String>,
) -> Element {
    let width = width.unwrap_or(120.0).max(1.0);
    let height = height.unwrap_or(32.0).max(1.0);
    let points = sparkline_points(&values, width, height);
    let aria_label = aria_label.unwrap_or_else(|| "趋势图".to_string());
    let view_box = format!("0 0 {width} {height}");
    let width_attr = width.to_string();
    let height_attr = height.to_string();
    let resolved_component_id = component_id.unwrap_or_else(|| "sparkline-default".to_string());
    rsx! {
        svg { class: "stitch-sparkline", view_box, width: width_attr, height: height_attr, role: "img", "aria-label": aria_label, "data-component-id": resolved_component_id, "data-component-type": "sparkline", "data-component-variant": "default",
            polyline { points, fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
        }
    }
}

pub(crate) fn sparkline_points(values: &[f32], width: f32, height: f32) -> String {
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
pub fn Timeline(
    items: Vec<String>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "timeline-default".to_string());
    rsx! {
        section { class: "stitch-timeline", "data-component-id": resolved_component_id, "data-component-type": "timeline", "data-component-variant": "default",
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            ol { class: "timeline-list",
                {items.iter().enumerate().map(|(index, item)| rsx! { li { key: "{index}", span { class: "timeline-dot", aria_hidden: "true" } span { class: "timeline-content", "{item}" } } })}
            }
        }
    }
}

/// List 组件。
#[component]
pub fn List(
    items: Vec<String>,
    title: Option<String>,
    ordered: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let ordered = ordered.unwrap_or(false);
    let variant = if ordered { "ordered" } else { "default" };
    let resolved_component_id = component_id.unwrap_or_else(|| "list-default".to_string());
    rsx! {
        section { class: "stitch-list", "data-component-id": resolved_component_id, "data-component-type": "list", "data-component-variant": variant,
            if let Some(title) = title { h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            if ordered {
                ol { class: "stitch-list-items", {items.iter().map(|item| rsx! { li { "{item}" } })} }
            } else {
                ul { class: "stitch-list-items", {items.iter().map(|item| rsx! { li { "{item}" } })} }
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
    aria_label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let variant = variant.unwrap_or_else(|| "status".to_string());
    let variant = match variant.as_str() {
        "numeric" => "numeric",
        "success" => "success",
        "warning" => "warning",
        "error" => "error",
        "info" => "info",
        "dot" => "dot",
        _ => "status",
    };
    let dot = dot.unwrap_or(variant == "dot");
    let resolved_component_id = component_id.unwrap_or_else(|| match variant {
        "numeric" => "badge-numeric".to_string(),
        "success" => "badge-success".to_string(),
        "warning" => "badge-warning".to_string(),
        "error" => "badge-error".to_string(),
        "info" => "badge-info".to_string(),
        "dot" => "badge-dot".to_string(),
        _ => "badge-status".to_string(),
    });
    rsx! { span { class: format!("badge stitch-badge badge-{variant}"), aria_label, "data-component-id": resolved_component_id, "data-component-type": "badge", "data-component-variant": variant,
        if dot { span { class: "inline-block w-2 h-2 rounded-full bg-light-primary", aria_hidden: "true" } }
        if let Some(count) = count { span { class: "tabular-nums", "{count}" } } else if !label.is_empty() { span { "{label}" } }
    } }
}

/// Heatmap 组件。
#[component]
pub fn Heatmap(
    values: Vec<u32>,
    columns: Option<usize>,
    max: Option<u32>,
    label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let columns = columns.unwrap_or(7).clamp(1, 24);
    let max = max
        .unwrap_or_else(|| values.iter().copied().max().unwrap_or(1))
        .max(1);
    let label = label.unwrap_or_else(|| "热力图".to_string());
    let style = format!("grid-template-columns: repeat({columns}, minmax(0, 1fr));");
    let resolved_component_id = component_id.unwrap_or_else(|| "heatmap-default".to_string());
    rsx! { div { class: "stitch-heatmap", style, role: "img", aria_label: label, "data-component-id": resolved_component_id, "data-component-type": "heatmap", "data-component-variant": "default",
        {values.iter().enumerate().map(|(index, value)| { let level = heatmap_level(*value, max); rsx! { span { class: format!("heatmap-cell heatmap-level-{level}"), key: "{index}", title: format!("{value}"), aria_label: format!("{value} / {max}") } } })}
    } }
}

pub(crate) fn heatmap_level(value: u32, max: u32) -> u32 {
    let max = max.max(1);
    let value = value.clamp(0, max);
    // u64 中间值避免大 value 时 `value * 4` 溢出 u32。
    (value as u64 * 4 / max as u64) as u32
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let active = active.unwrap_or_default();
    let aria_label = aria_label.unwrap_or_else(|| "树视图".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "tree-view-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        nav { class: "stitch-tree-view", aria_label, "data-component-id": resolved_component_id, "data-component-type": "tree-view", "data-component-variant": variant,
            ul { class: "tree-root", {items.iter().map(|node| render_tree_node(node, &active, onchange, disabled))} }
        }
    }
}

pub(crate) fn render_tree_node(
    node: &TreeNode,
    active: &str,
    onchange: EventHandler<String>,
    disabled: bool,
) -> Element {
    let value = shared_str(&node.label);
    let selected = active == node.label;
    let has_children = !node.children.is_empty();
    let active = active.to_string();
    rsx! {
        li {
            button {
                class: if selected { "tree-node active" } else { "tree-node" },
                r#type: "button",
                aria_expanded: if has_children { selected.to_string() } else { "" },
                aria_current: if selected { "true" } else { "" },
                disabled,
                onclick: move |_| {
                    if disabled {
                        return;
                    }
                    onchange.call(value.to_string());
                },
                "{node.label}"
            }
            if has_children {
                ul { {node.children.iter().map(|child| render_tree_node(child, &active, onchange, disabled))} }
            }
        }
    }
}

/// Kanban 组件。
#[component]
pub fn Kanban(
    columns: Vec<(String, Vec<String>)>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "kanban-default".to_string());
    rsx! {
        section { class: "stitch-kanban", aria_label: title.as_deref().unwrap_or("Kanban"), "data-component-id": resolved_component_id, "data-component-type": "kanban", "data-component-variant": "default",
            if let Some(title) = title.as_ref() { h3 { class: "m-0", "{title}" } }
            div { class: "kanban-board",
                {columns.iter().map(|(column_title, items)| rsx! { section { class: "kanban-column", h4 { class: "m-0", "{column_title}" } if items.is_empty() { p { class: "kpi-note", "暂无卡片" } } else { div { class: "kanban-cards", {items.iter().map(|item| rsx! { article { class: "kanban-card", "{item}" } })} } } } })}
            }
        }
    }
}

/// Masonry 组件。
#[component]
pub fn Masonry(
    items: Vec<String>,
    columns: Option<usize>,
    component_id: Option<String>,
) -> Element {
    let columns = columns.unwrap_or(3).clamp(1, 6);
    let style = format!("column-count: {columns};");
    let resolved_component_id = component_id.unwrap_or_else(|| "masonry-default".to_string());
    rsx! { div { class: "stitch-masonry", style, "data-component-id": resolved_component_id, "data-component-type": "masonry", "data-component-variant": "default", {items.iter().map(|item| rsx! { article { class: "masonry-item", "{item}" } })} } }
}

#[derive(Clone, Debug, PartialEq)]
/// MarkdownBlock 数据类型。
pub enum MarkdownBlock {
    Heading(u8, String),
    Paragraph(String),
    Bullet(String),
    Code(String),
}

/// MarkdownPreview 组件。
#[component]
pub fn MarkdownPreview(
    value: String,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let blocks = markdown_blocks(&value);
    let resolved_component_id =
        component_id.unwrap_or_else(|| "markdown-preview-default".to_string());
    rsx! { article { class: "stitch-markdown-preview", aria_label: title.as_deref().unwrap_or("Markdown Preview"), "data-component-id": resolved_component_id, "data-component-type": "markdown-preview", "data-component-variant": "default",
        if let Some(title) = title.as_ref() { h3 { class: "m-0", "{title}" } }
        {blocks.iter().map(|block| match block {
            MarkdownBlock::Heading(level, text) => rsx! { h4 { class: format!("markdown-heading-{level}"), "{text}" } },
            MarkdownBlock::Paragraph(text) => rsx! { p { "{text}" } },
            MarkdownBlock::Bullet(text) => rsx! { ul { li { "{text}" } } },
            MarkdownBlock::Code(code) => rsx! { pre { class: "code-block", code { "{code}" } } },
        })}
    } }
}

pub(crate) fn markdown_blocks(value: &str) -> Vec<MarkdownBlock> {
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

/// JsonViewer 组件。
#[component]
pub fn JsonViewer(
    value: String,
    title: Option<String>,
    max_height: Option<String>,
    component_id: Option<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "JSON".to_string());
    let style = max_height
        .map(|height| format!("max-height: {height}; overflow:auto;"))
        .unwrap_or_default();
    let resolved_component_id = component_id.unwrap_or_else(|| "json-viewer-default".to_string());
    rsx! { section { class: "stitch-json-viewer", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "json-viewer", "data-component-variant": "default", header { class: "kpi-head", span { class: "mono", "{title}" } span { class: "badge", "json" } } pre { class: "code-block json-viewer-pre", style, code { "{value}" } } } }
}

/// DiffViewer 组件。
#[component]
pub fn DiffViewer(
    old: String,
    new: String,
    filename: Option<String>,
    component_id: Option<String>,
) -> Element {
    let filename = filename.unwrap_or_else(|| "diff".to_string());
    let diff = unified_diff_lines(&old, &new);
    let resolved_component_id = component_id.unwrap_or_else(|| "diff-viewer-default".to_string());
    rsx! {
        section { class: "stitch-diff-viewer", aria_label: format!("{filename} diff"), "data-component-id": resolved_component_id, "data-component-type": "diff-viewer", "data-component-variant": "default",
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

pub(crate) fn unified_diff_lines(old: &str, new: &str) -> Vec<(String, String)> {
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

/// Terminal 组件。
#[component]
pub fn Terminal(
    lines: Vec<String>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "terminal".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "terminal-default".to_string());
    rsx! {
        section { class: "stitch-terminal", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "terminal", "data-component-variant": "default",
            header { class: "terminal-head", span { class: "mono", "{title}" } span { class: "badge", "shell" } }
            pre { class: "terminal terminal-lines", style: "white-space: pre-wrap; overflow-wrap: anywhere;", "{lines.join(\"\\n\")}" }
        }
    }
}

/// LogStream 组件。
#[component]
pub fn LogStream(
    lines: Vec<String>,
    title: Option<String>,
    component_id: Option<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "日志".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "log-stream-default".to_string());
    rsx! {
        section { class: "stitch-log-stream", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "log-stream", "data-component-variant": "default",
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
pub fn ChatBubble(
    message: String,
    role: Option<String>,
    author: Option<String>,
    component_id: Option<String>,
) -> Element {
    let role = role.unwrap_or_else(|| "assistant".to_string());
    let user = role == "user";
    let class = if user {
        "stitch-chat-bubble user"
    } else {
        "stitch-chat-bubble assistant"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if user {
            "chat-bubble-user".to_string()
        } else {
            "chat-bubble-assistant".to_string()
        }
    });
    rsx! {
        article { class, "data-component-id": resolved_component_id, "data-component-type": "chat-bubble", "data-component-variant": if user { "user" } else { "assistant" },
            if let Some(author) = author { span { class: "kpi-note", "{author}" } }
            p { class: "chat-bubble-message", "{message}" }
        }
    }
}

/// SyncStatus 组件。
#[component]
pub fn SyncStatus(
    label: String,
    status: Option<String>,
    detail: Option<String>,
    component_id: Option<String>,
) -> Element {
    let status = status.unwrap_or_else(|| "synced".to_string());
    let icon = match status.as_str() {
        "syncing" => "sync",
        "pending" => "schedule",
        "error" => "error",
        _ => "check_circle",
    };
    let resolved_component_id = component_id.unwrap_or_else(|| format!("sync-status-{status}"));
    rsx! {
        div { class: format!("stitch-sync-status sync-{status}"), role: "status", "data-component-id": resolved_component_id, "data-component-type": "sync-status", "data-component-variant": status.as_str(),
            {Icon(icon, "material-symbols-outlined")}
            div { span { class: "field-label", "{label}" } if let Some(detail) = detail { p { class: "kpi-note m-0", "{detail}" } } }
        }
    }
}

/// ReleaseNotes 组件。
#[component]
pub fn ReleaseNotes(
    version: String,
    title: String,
    items: Vec<String>,
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "release-notes-default".to_string());
    rsx! {
        article { class: "stitch-release-notes", "data-component-id": resolved_component_id, "data-component-type": "release-notes", "data-component-variant": "default",
            header { span { class: "badge", "{version}" } h3 { class: "m-0 font-headline text-title-md", "{title}" } }
            ul { class: "release-notes-list", {items.iter().map(|item| rsx! { li { "{item}" } })} }
        }
    }
}

/// MetricRing 组件。
#[component]
pub fn MetricRing(
    value: u32,
    max: Option<u32>,
    label: String,
    component_id: Option<String>,
) -> Element {
    let max = max.unwrap_or(100).max(1);
    let value = value.clamp(0, max);
    let percent = metric_ring_percent(value, max);
    let radius = 28.0_f32;
    let circumference = 2.0 * std::f32::consts::PI * radius;
    let dash_offset = circumference * (1.0 - percent / 100.0);
    let dash_array = circumference.to_string();
    let dash_offset = dash_offset.to_string();
    let resolved_component_id = component_id.unwrap_or_else(|| "metric-ring-default".to_string());
    rsx! {
        div { class: "stitch-metric-ring", "data-component-id": resolved_component_id, "data-component-type": "metric-ring", "data-component-variant": "default",
            svg { view_box: "0 0 72 72", width: "72", height: "72", role: "img", "aria-label": format!("{label} {percent:.0}%"),
                circle { cx: "36", cy: "36", r: "28", fill: "none", stroke: "var(--outline-variant)", stroke_width: "8" }
                circle { cx: "36", cy: "36", r: "28", fill: "none", stroke: "var(--primary)", stroke_width: "8", stroke_linecap: "round", stroke_dasharray: dash_array, stroke_dashoffset: dash_offset, transform: "rotate(-90 36 36)" }
                text { x: "36", y: "40", text_anchor: "middle", font_size: "13", fill: "currentColor", "{percent:.0}%" }
            }
            span { class: "field-label", "{label}" }
        }
    }
}

pub(crate) fn metric_ring_percent(value: u32, max: u32) -> f32 {
    let max = max.max(1);
    let value = value.clamp(0, max);
    value as f32 / max as f32 * 100.0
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
    component_id: Option<String>,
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
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if is_dark {
            "progress-dark".to_string()
        } else {
            "progress-default".to_string()
        }
    });
    rsx! {
        div { class: rendered_class, id, "data-component-id": resolved_component_id, "data-component-type": "progress", "data-component-variant": rendered_variant,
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
pub fn Steps(
    items: Vec<String>,
    current: usize,
    aria_label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let current = current.min(items.len().saturating_sub(1));
    let aria_label = aria_label.unwrap_or_else(|| "步骤".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "steps-default".to_string());
    rsx! {
        ol { class: "stitch-steps", aria_label, "data-component-id": resolved_component_id, "data-component-type": "steps", "data-component-variant": "default",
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let aria_label = aria_label.unwrap_or_else(|| "选项".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "segmented-control-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-segmented-control", role: "radiogroup", aria_label, aria_orientation: "horizontal", aria_disabled: if disabled { Some("true") } else { None }, "data-component-id": resolved_component_id, "data-component-type": "segmented-control", "data-component-variant": variant,
            {items.iter().map(|item| {
                let value = shared_str(item);
                let selected = active == *item;
                let class = if selected { "selected" } else { "" };
                rsx! {
                    button {
                        class,
                        r#type: "button",
                        role: "radio",
                        aria_checked: selected.to_string(),
                        tabindex: if disabled { "-1" } else if selected { "0" } else { "-1" },
                        disabled,
                        onclick: move |_| {
                            if disabled {
                                return;
                            }
                            onchange.call(value.to_string());
                        },
                        "{item}"
                    }
                }
            })}
        }
    }
}
