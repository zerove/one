//! Stitch 原语 — 导航与布局辅助域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::form::Kbd;
use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;
use std::collections::BTreeSet;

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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let total = total.max(1);
    let page = page.clamp(1, total);
    let at_start = disabled || page == 1;
    let at_end = disabled || page == total;
    let mut rendered_class = "stitch-pagination pager".to_string();
    if let Some(extra) = class {
        if !extra.is_empty() {
            rendered_class.push(' ');
            rendered_class.push_str(&extra);
        }
    }
    let rendered_variant = variant.unwrap_or_else(|| "default".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if rendered_variant == "dark-mobile" {
            "pagination-dark-mobile".to_string()
        } else {
            "pagination-default".to_string()
        }
    });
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
        nav { class: rendered_class, aria_label: aria_label.unwrap_or_else(|| "分页".to_string()), "data-component-id": resolved_component_id, "data-component-type": "pagination", "data-component-variant": rendered_variant,
            if has_range_label { span { class: "pagination-summary field-description", "{range_label}" } }
            span { class: "pagination-controls",
                button { r#type: "button", disabled: at_start, aria_label: "上一页", onclick: move |_| { if disabled { return; } onchange.call(page - 1); }, "上一页" }
                {items.iter().map(|item| match item {
                    Some(n) => {
                        let n = *n;
                        let class = if n == page { "active" } else { "" };
                        let current = n == page;
                        rsx! { button { class, r#type: "button", disabled, aria_current: if current { Some("page") } else { None }, onclick: move |_| { if disabled { return; } onchange.call(n); }, "{n}" } }
                    }
                    None => rsx! { span { class: "pagination-ellipsis", aria_hidden: "true", "…" } },
                })}
                button { r#type: "button", disabled: at_end, aria_label: "下一页", onclick: move |_| { if disabled { return; } onchange.call(page + 1); }, "下一页" }
            }
        }
    }
}

pub(crate) fn pagination_items(page: u32, total: u32, max_visible: usize) -> Vec<Option<u32>> {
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

/// PageHeader 组件。
#[component]
pub fn PageHeader(
    title: String,
    description: Option<String>,
    badge: Option<String>,
    actions: Option<Element>,
    onback: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "page-header-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        header { class: "stitch-page-header w-full p-5 rounded-lg bg-light-surface-container-lowest border border-light-outline-variant flex flex-wrap items-center justify-between gap-4", "data-component-id": resolved_component_id, "data-component-type": "page-header", "data-component-variant": variant,
            div { class: "flex items-start gap-3 min-w-0",
                if let Some(onback) = onback {
                    button {
                        class: "mt-0.5 inline-flex items-center justify-center w-9 h-9 rounded-lg border border-light-outline-variant text-light-on-surface",
                        r#type: "button",
                        aria_label: "返回上一页",
                        disabled,
                        onclick: move |evt| {
                            if disabled {
                                return;
                            }
                            onback.call(evt);
                        },
                        {Icon("arrow_back", "material-symbols-outlined text-lg")}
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

/// Sidebar 组件。
#[component]
pub fn Sidebar(
    items: Vec<String>,
    active: String,
    title: Option<String>,
    onchange: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let title = title.unwrap_or_else(|| "导航".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "sidebar-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        aside { class: "stitch-sidebar", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "sidebar", "data-component-variant": variant,
            h3 { class: "m-0 font-headline text-title-md", "{title}" }
            ul { class: "sidebar-menu",
                {items.iter().map(|item| {
                    let value = shared_str(item);
                    let selected = active == *item;
                    rsx! { li { button { class: if selected { "menu-item active" } else { "menu-item" }, r#type: "button", aria_current: if selected { "page" } else { "" }, disabled, onclick: move |_| { if disabled { return; } onchange.call(value.to_string()); }, "{item}" } } }
                })}
            }
        }
    }
}

/// 品牌字标：全站唯一字标结构（`wb-brand > wb-logo`），文案由调用方传入。
/// `children` 为字标后的尾随徽章（可选，空 Element 表示无尾随内容），
/// 渲染时与字标同行（`.wb-brand` 为 flex 布局）。
/// 样式只定义在 app-shell 的 BASE_CSS（`.wb-brand`/`.wb-logo`），此处不带样式。
#[component]
pub fn BrandMark(brand: String, children: Element) -> Element {
    rsx! {
        span { class: "wb-brand", span { class: "wb-logo", "{brand}" } {children} }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "navbar-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        nav { class: "stitch-navbar", aria_label: "主导航", "data-component-id": resolved_component_id, "data-component-type": "navbar", "data-component-variant": variant,
            BrandMark { brand, children: rsx! {} }
            div { class: "navbar-items",
                {items.iter().map(|item| {
                    let value = shared_str(item);
                    let selected = active == *item;
                    rsx! { button { class: if selected { "navbar-link active" } else { "navbar-link" }, r#type: "button", aria_current: if selected { "page" } else { "" }, disabled, onclick: move |_| { if disabled { return; } onchange.call(value.to_string()); }, "{item}" } }
                })}
            }
            if let Some(actions) = actions { div { class: "navbar-actions", {actions} } }
        }
    }
}

/// BottomNav 组件。
#[component]
pub fn BottomNav(
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "bottom-nav-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        nav { class: "stitch-bottom-nav", aria_label: "底部导航", "data-component-id": resolved_component_id, "data-component-type": "bottom-nav", "data-component-variant": variant,
            {items.iter().map(|item| {
                let value = shared_str(item);
                let selected = active == *item;
                rsx! { button { class: if selected { "bottom-nav-item active" } else { "bottom-nav-item" }, r#type: "button", aria_current: if selected { "page" } else { "" }, disabled, onclick: move |_| { if disabled { return; } onchange.call(value.to_string()); }, "{item}" } }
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
    component_id: Option<String>,
) -> Element {
    let active = active.unwrap_or_default();
    let aria_label = aria_label.unwrap_or_else(|| "页面目录".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "anchor-default".to_string());
    rsx! {
        nav { class: "stitch-anchor", aria_label, "data-component-id": resolved_component_id, "data-component-type": "anchor", "data-component-variant": "default",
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
    component_id: Option<String>,
) -> Element {
    let resolved_component_id = component_id.unwrap_or_else(|| "app-shell-default".to_string());
    rsx! {
        div { class: "stitch-app-shell", "data-component-id": resolved_component_id, "data-component-type": "app-shell", "data-component-variant": "default",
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
pub fn BackTop(
    label: Option<String>,
    onclick: EventHandler<MouseEvent>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let label = label.unwrap_or_else(|| "返回顶部".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "back-top-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        button {
            class: "stitch-back-top",
            r#type: "button",
            aria_label: label.as_str(),
            title: label.as_str(),
            disabled,
            onclick: move |evt| {
                if disabled {
                    return;
                }
                onclick.call(evt);
            },
            "data-component-id": resolved_component_id,
            "data-component-type": "back-top",
            "data-component-variant": variant,
            "↑"
        }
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
    disabled: Option<bool>,
    readonly: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let readonly = readonly.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "filter-bar-default".to_string());
    let variant = if disabled {
        "disabled"
    } else if readonly {
        "readonly"
    } else {
        "default"
    };
    rsx! {
        section { class: "stitch-filter-bar", "data-component-id": resolved_component_id, "data-component-type": "filter-bar", "data-component-variant": variant,
            input {
                class: "field-input",
                r#type: "search",
                value: "{query}",
                placeholder: "搜索…",
                aria_label: "搜索",
                disabled,
                readonly,
                oninput: move |evt| {
                    if disabled || readonly {
                        return;
                    }
                    oninput.call(evt.value());
                }
            }
            QuickFilterPills { items: filters, active, onchange, disabled: Some(disabled) }
        }
    }
}

/// QuickFilterPills 组件。
#[component]
pub fn QuickFilterPills(
    items: Vec<String>,
    active: String,
    onchange: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id =
        component_id.unwrap_or_else(|| "quick-filter-pills-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-quick-filter-pills", role: "group", aria_label: "快速筛选", "data-component-id": resolved_component_id, "data-component-type": "quick-filter-pills", "data-component-variant": variant,
            {items.iter().map(|item| {
                let value = shared_str(item);
                let selected = active == *item;
                rsx! {
                    button {
                        class: if selected { "quick-filter-pill active" } else { "quick-filter-pill" },
                        r#type: "button",
                        aria_pressed: selected.to_string(),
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

/// Divider 组件。
#[component]
pub fn Divider(
    label: Option<String>,
    vertical: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let vertical = vertical.unwrap_or(false);
    let class = if vertical {
        "stitch-divider vertical"
    } else {
        "stitch-divider"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if label.is_some() {
            "divider-labeled".to_string()
        } else {
            "divider-default".to_string()
        }
    });
    let variant = if vertical {
        "vertical"
    } else if label.is_some() {
        "labeled"
    } else {
        "default"
    };
    rsx! {
        div { class, role: "separator", aria_orientation: if vertical { "vertical" } else { "horizontal" }, "data-component-id": resolved_component_id, "data-component-type": "divider", "data-component-variant": variant,
            if let Some(label) = label { span { class: "divider-label", "{label}" } }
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
    component_id: Option<String>,
) -> Element {
    let orientation = orientation.unwrap_or_else(|| "horizontal".to_string());
    let vertical = orientation == "vertical";
    let class = if vertical {
        "stitch-split-pane vertical"
    } else {
        "stitch-split-pane horizontal"
    };
    rsx! {
        section { class, "data-component-id": component_id.unwrap_or_else(|| if vertical { "split-pane-dark".to_string() } else { "split-pane-default".to_string() }), "data-component-type": "split-pane", "data-component-variant": if vertical { "vertical" } else { "horizontal" },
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let len = items.len();
    let aria_label = aria_label.unwrap_or_else(|| "轮播".to_string());
    if len == 0 {
        return rsx! { div { class: "stitch-carousel empty-state", role: "region", aria_label, "暂无内容" } };
    }
    let resolved_component_id = component_id.unwrap_or_else(|| "carousel-default".to_string());
    let current_index = active.min(len - 1);
    let previous_index = wrapping_index(current_index, len, -1);
    let next_index = wrapping_index(current_index, len, 1);
    let current = items[current_index].as_str();
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        section { class: "stitch-carousel", role: "region", aria_label, aria_roledescription: "carousel", "data-component-id": resolved_component_id, "data-component-type": "carousel", "data-component-variant": variant,
            button { class: "carousel-control", r#type: "button", aria_label: "上一项", disabled, onclick: move |_| { if disabled { return; } onchange.call(previous_index); }, "‹" }
            div { class: "carousel-stage", aria_live: "polite", "{current}" }
            button { class: "carousel-control", r#type: "button", aria_label: "下一项", disabled, onclick: move |_| { if disabled { return; } onchange.call(next_index); }, "›" }
            div { class: "carousel-indicators", role: "tablist", aria_label: "轮播指示器",
                {(0..len).map(|index| {
                    let selected = index == current_index;
                    rsx! { button { class: if selected { "selected" } else { "" }, r#type: "button", role: "tab", aria_selected: selected.to_string(), aria_label: format!("第 {} 项", index + 1), disabled, onclick: move |_| { if disabled { return; } onchange.call(index); } } }
                })}
            }
        }
    }
}

pub(crate) fn wrapping_index(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let len = len as isize;
    let current = current as isize;
    (current + delta).rem_euclid(len) as usize
}

/// FloatingActionButton 组件。
#[component]
pub fn FloatingActionButton(
    label: String,
    icon: Option<String>,
    onclick: EventHandler<MouseEvent>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let icon = icon.unwrap_or_else(|| "add".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "fab-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        button {
            class: "stitch-floating-action-button",
            r#type: "button",
            aria_label: label.as_str(),
            title: label.as_str(),
            disabled,
            onclick: move |evt| {
                if disabled {
                    return;
                }
                onclick.call(evt);
            },
            "data-component-id": resolved_component_id,
            "data-component-type": "floating-action-button",
            "data-component-variant": variant,
            {Icon(&icon, "material-symbols-outlined")}
        }
    }
}

/// FloatingToolbar 组件。
#[component]
pub fn FloatingToolbar(
    items: Vec<String>,
    title: Option<String>,
    onchoose: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let title = title.unwrap_or_else(|| "浮动工具栏".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "floating-toolbar-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-floating-toolbar", role: "toolbar", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "floating-toolbar", "data-component-variant": variant,
            {items.iter().map(|item| {
                let value = shared_str(item);
                rsx! {
                    button {
                        r#type: "button",
                        aria_label: item.as_str(),
                        title: item.as_str(),
                        disabled,
                        onclick: move |_| {
                            if disabled {
                                return;
                            }
                            onchoose.call(value.to_string());
                        },
                        "{item}"
                    }
                }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "split-button-disabled".to_string()
        } else if open {
            "split-button-dark".to_string()
        } else {
            "split-button-primary".to_string()
        }
    });
    let variant = if disabled {
        "disabled"
    } else if open {
        "open"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-split-button", "data-component-id": resolved_component_id, "data-component-type": "split-button", "data-component-variant": variant,
            button { class: "split-button-main", r#type: "button", disabled, onclick: move |evt| { if disabled { return; } onclick.call(evt); }, "{label}" }
            button { class: "split-button-toggle", r#type: "button", aria_label: "更多操作", aria_expanded: open.to_string(), aria_haspopup: "menu", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "▾" }
            if open && !disabled {
                ul { class: "stitch-dropdown-menu", role: "menu",
                    {menu_items.iter().map(|item| {
                        let value = shared_str(item);
                        rsx! { li { button { r#type: "button", role: "menuitem", onclick: move |_| { if disabled { return; } onchoose.call(value.to_string()); ontoggle.call(false); }, "{item}" } } }
                    })}
                }
            }
        }
    }
}

/// ShortcutBar 组件。
#[component]
pub fn ShortcutBar(
    items: Vec<(String, String)>,
    aria_label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let aria_label = aria_label.unwrap_or_else(|| "快捷键".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "shortcut-bar-default".to_string());
    rsx! {
        div { class: "stitch-shortcut-bar", aria_label, "data-component-id": resolved_component_id, "data-component-type": "shortcut-bar", "data-component-variant": "default",
            {items.iter().map(|(keys, label)| {
                let keys = keys.split('+').map(|key| key.trim().to_string()).collect::<Vec<_>>();
                rsx! { span { class: "shortcut-item", Kbd { keys } span { "{label}" } } }
            })}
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "copy-button-disabled".to_string()
        } else if copied {
            "copy-button-copied".to_string()
        } else {
            "copy-button-default".to_string()
        }
    });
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
    let variant = if disabled {
        "disabled"
    } else if copied {
        "copied"
    } else {
        "default"
    };
    rsx! {
        button {
            class,
            r#type: "button",
            aria_label: if copied { "已复制" } else { "复制" },
            disabled,
            "data-component-id": resolved_component_id,
            "data-component-type": "copy-button",
            "data-component-variant": variant,
            onclick: move |evt| {
                if disabled {
                    return;
                }
                onclick.call(evt);
            },
            {Icon(if copied { "check" } else { "content_copy" }, "material-symbols-outlined text-title-md")}
            span { class: "font-label text-label-md", "{shown_label}" }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = pending || disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| "server-action".to_string());
    let variant = if disabled && !pending {
        "disabled"
    } else if pending {
        "pending"
    } else {
        "default"
    };
    rsx! {
        div { class: "stitch-server-action", "data-component-id": resolved_component_id, "data-component-type": "server-action", "data-component-variant": variant,
            button {
                class: "btn-primary",
                r#type: "button",
                disabled,
                aria_busy: pending.to_string(),
                onclick: move |evt| {
                    if disabled {
                        return;
                    }
                    if let Some(onclick) = onclick {
                        onclick.call(evt);
                    }
                },
                if pending { "体检中…" } else { "{label}" }
            }
            if let Some(success) = success { span { class: "badge", role: "status", "{success}" } }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let code_to_copy = shared_str(&code);
    let resolved_component_id = component_id.unwrap_or_else(|| "code-block-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        section { class: "stitch-code-block code-block-shell", "data-component-id": resolved_component_id, "data-component-type": "code-block", "data-component-variant": variant,
            header { class: "stitch-code-head",
                span { class: "mono", "{filename}" }
                span { class: "badge", "{language}" }
                button {
                    class: "btn-ghost",
                    r#type: "button",
                    aria_label: "复制代码",
                    disabled,
                    onclick: move |_| {
                        if disabled {
                            return;
                        }
                        oncopy.call(code_to_copy.to_string());
                    },
                    "复制"
                }
            }
            pre { class: "code-block", code { "{code}" } }
        }
    }
}
