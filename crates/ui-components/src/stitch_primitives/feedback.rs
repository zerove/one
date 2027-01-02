//! Stitch 原语 — 反馈与状态域（自 stitch_primitives 拆分，状态由调用方持有）。

use super::icon::Icon;
use super::shared_str;
use dioxus::prelude::*;

/// Banner 组件。
#[component]
pub fn Banner(
    title: Option<String>,
    message: String,
    status: Option<String>,
    actions: Option<Element>,
    onclose: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let status = status.unwrap_or_else(|| "info".to_string());
    let icon = match status.as_str() {
        "success" => "check_circle",
        "warning" => "warning",
        "error" => "error",
        _ => "info",
    };
    let resolved_component_id = component_id.unwrap_or_else(|| format!("banner-{status}"));
    let class_name = format!("stitch-banner banner-{status}");
    let variant = if disabled {
        format!("{status}-disabled")
    } else {
        status
    };
    rsx! {
        div { class: class_name, role: "status", "data-component-id": resolved_component_id, "data-component-type": "banner", "data-component-variant": variant,
            {Icon(icon, "material-symbols-outlined")}
            div { class: "banner-body",
                if let Some(title) = title { strong { "{title}" } }
                p { class: "m-0", "{message}" }
            }
            if let Some(actions) = actions { div { class: "banner-actions", {actions} } }
            if let Some(onclose) = onclose {
                button {
                    class: "btn-ghost",
                    r#type: "button",
                    aria_label: "关闭提示",
                    disabled,
                    onclick: move |evt| {
                        if disabled {
                            return;
                        }
                        onclose.call(evt);
                    },
                    "×"
                }
            }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let unread_count = unread_count.unwrap_or(0);
    let resolved_component_id =
        component_id.unwrap_or_else(|| "notification-center-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        section { class: "stitch-notification-center", "data-component-id": resolved_component_id, "data-component-type": "notification-center", "data-component-variant": variant,
            button {
                class: "notification-trigger",
                r#type: "button",
                aria_expanded: open.to_string(),
                aria_haspopup: "dialog",
                disabled,
                onclick: move |_| {
                    if disabled {
                        return;
                    }
                    ontoggle.call(!open);
                },
                {Icon("notifications", "material-symbols-outlined")}
                span { "通知" }
                if unread_count > 0 { span { class: "notification-count", aria_label: format!("{unread_count} 条未读"), "{unread_count}" } }
            }
            if open && !disabled {
                div { class: "notification-panel", role: "dialog", aria_label: "通知中心",
                    header { class: "notification-head",
                        strong { "通知" }
                        if let Some(onclear) = onclear {
                            button {
                                class: "btn-ghost",
                                r#type: "button",
                                disabled,
                                onclick: move |evt| {
                                    if disabled {
                                        return;
                                    }
                                    onclear.call(evt);
                                },
                                "清空"
                            }
                        }
                    }
                    if items.is_empty() { p { class: "kpi-note", "暂无通知" } } else { ul { class: "notification-list", {items.iter().map(|item| rsx! { li { "{item}" } })} } }
                }
            }
        }
    }
}

/// EmptyPermission 组件。
#[component]
pub fn EmptyPermission(
    title: Option<String>,
    description: Option<String>,
    action_label: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let title = title.unwrap_or_else(|| "暂无权限".to_string());
    let description = description.unwrap_or_else(|| "请联系管理员授权后继续。".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "empty-permission-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-empty-permission empty-state", "data-component-id": resolved_component_id, "data-component-type": "empty-permission", "data-component-variant": variant,
            {Icon("lock", "material-symbols-outlined")}
            h3 { class: "m-0", "{title}" }
            p { class: "kpi-note", "{description}" }
            if let Some(action_label) = action_label {
                button {
                    class: "btn-primary",
                    r#type: "button",
                    disabled,
                    onclick: move |evt| {
                        if disabled {
                            return;
                        }
                        if let Some(onclick) = onclick {
                            onclick.call(evt);
                        }
                    },
                    "{action_label}"
                }
            }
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
    component_id: Option<String>,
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
    let resolved_component_id = component_id.unwrap_or_else(|| "result-default".to_string());
    rsx! {
        section { class: format!("stitch-result result-{tone}"), role: "status", "data-component-id": resolved_component_id, "data-component-type": "result", "data-component-variant": tone,
            div { class: format!("result-icon result-icon-{tone}"), aria_hidden: "true", {Icon(icon, "material-symbols-outlined")} }
            div { class: "result-body",
                h2 { class: "m-0 font-headline text-title-lg text-light-on-surface", "{title}" }
                if let Some(description) = description { p { class: "m-0 mt-1 font-body text-body-sm text-light-on-surface-variant", "{description}" } }
            }
            if let Some(actions) = actions { div { class: "result-actions", {actions} } }
        }
    }
}

/// Countdown 组件。
#[component]
pub fn Countdown(
    remaining_seconds: u64,
    label: Option<String>,
    component_id: Option<String>,
) -> Element {
    let label = label.unwrap_or_else(|| "倒计时".to_string());
    let (days, hours, minutes, seconds) = countdown_parts(remaining_seconds);
    let resolved_component_id = component_id.unwrap_or_else(|| "countdown-blocks".to_string());
    rsx! {
        section { class: "stitch-countdown", aria_label: label, role: "timer", "data-component-id": resolved_component_id, "data-component-type": "countdown", "data-component-variant": "default",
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

pub(crate) fn countdown_parts(remaining_seconds: u64) -> (u64, u64, u64, u64) {
    let days = remaining_seconds / 86_400;
    let hours = remaining_seconds % 86_400 / 3_600;
    let minutes = remaining_seconds % 3_600 / 60;
    let seconds = remaining_seconds % 60;
    (days, hours, minutes, seconds)
}

/// PermissionMatrix 组件。
#[component]
pub fn PermissionMatrix(
    roles: Vec<String>,
    permissions: Vec<String>,
    grants: Vec<String>,
    ontoggle: EventHandler<String>,
    aria_label: Option<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let aria_label = aria_label.unwrap_or_else(|| "权限矩阵".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "permission-matrix-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        section { class: "stitch-permission-matrix", aria_label, "data-component-id": resolved_component_id, "data-component-type": "permission-matrix", "data-component-variant": variant,
            table { class: "permission-matrix-table",
                thead { tr { th { "权限" } {roles.iter().map(|role| rsx! { th { "{role}" } })} } }
                tbody {
                    {permissions.iter().map(|permission| {
                        rsx! { tr {
                            td { class: "mono", "{permission}" }
                            {roles.iter().map(|role| {
                                let key = format!("{role}:{permission}");
                                let checked = grants.contains(&key);
                                let event_key = shared_str(&key);
                                rsx! {
                                    td {
                                        input {
                                            r#type: "checkbox",
                                            checked,
                                            aria_label: key.as_str(),
                                            disabled,
                                            onchange: move |_| {
                                                if disabled {
                                                    return;
                                                }
                                                ontoggle.call(event_key.to_string());
                                            }
                                        }
                                    }
                                }
                            })}
                        } }
                    })}
                }
            }
        }
    }
}

/// VerificationBadge 组件。
#[component]
pub fn VerificationBadge(
    label: String,
    status: Option<String>,
    component_id: Option<String>,
) -> Element {
    let status = status.unwrap_or_else(|| "verified".to_string());
    let icon = match status.as_str() {
        "pending" => "pending",
        "rejected" | "error" => "cancel",
        _ => "verified",
    };
    let resolved_component_id =
        component_id.unwrap_or_else(|| "verification-badge-default".to_string());
    rsx! { span { class: format!("stitch-verification-badge verification-{status}"), "data-component-id": resolved_component_id, "data-component-type": "verification-badge", "data-component-variant": status.as_str(), {Icon(icon, "material-symbols-outlined")} span { "{label}" } } }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let featured = featured.unwrap_or(false);
    let cta_label = cta_label.unwrap_or_else(|| "选择套餐".to_string());
    let period = period.unwrap_or_else(|| "/ month".to_string());
    let class = if featured {
        "stitch-pricing-card featured"
    } else {
        "stitch-pricing-card"
    };
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if featured {
            "pricing-card-featured".to_string()
        } else {
            "pricing-card-default".to_string()
        }
    });
    let variant = if disabled {
        "disabled"
    } else if featured {
        "featured"
    } else {
        "default"
    };
    rsx! {
        article { class, "data-component-id": resolved_component_id, "data-component-type": "pricing-card", "data-component-variant": variant,
            if featured { span { class: "badge", "推荐" } }
            h3 { class: "m-0 font-headline text-title-lg", "{title}" }
            if let Some(description) = description { p { class: "kpi-note", "{description}" } }
            div { class: "pricing-price", strong { "{price}" } span { class: "kpi-note", "{period}" } }
            ul { class: "pricing-features", {features.iter().map(|feature| rsx! { li { "{feature}" } })} }
            button {
                class: if featured { "btn-primary" } else { "btn-outline" },
                r#type: "button",
                disabled,
                onclick: move |evt| {
                    if disabled {
                        return;
                    }
                    if let Some(onclick) = onclick {
                        onclick.call(evt);
                    }
                },
                "{cta_label}"
            }
        }
    }
}

/// Affix 组件。
#[component]
pub fn Affix(
    children: Element,
    sticky: Option<bool>,
    offset: Option<String>,
    component_id: Option<String>,
) -> Element {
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
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if sticky {
            "affix-default".to_string()
        } else {
            "affix-dark".to_string()
        }
    });
    rsx! { div { class, style, "data-component-id": resolved_component_id, "data-component-type": "affix", "data-component-variant": if sticky { "sticky" } else { "static" }, {children} } }
}

/// Watermark 组件。
#[component]
pub fn Watermark(
    children: Element,
    text: String,
    class: Option<String>,
    component_id: Option<String>,
) -> Element {
    let class = class.unwrap_or_default();
    let class = format!("stitch-watermark {class}");
    let resolved_component_id = component_id.unwrap_or_else(|| "watermark-default".to_string());
    rsx! { div { class, "data-component-id": resolved_component_id, "data-component-type": "watermark", "data-component-variant": "default", div { class: "watermark-content", {children} } span { class: "watermark-text", aria_hidden: "true", "{text}" } } }
}

/// ImagePreview 组件。
#[component]
pub fn ImagePreview(
    src: String,
    alt: String,
    open: bool,
    ontoggle: EventHandler<bool>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "image-preview-disabled".to_string()
        } else if open {
            "image-preview-dark".to_string()
        } else {
            "image-preview-default".to_string()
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
        div { class: "stitch-image-preview", "data-component-id": resolved_component_id, "data-component-type": "image-preview", "data-component-variant": variant,
            button { class: "image-preview-trigger", r#type: "button", aria_label: format!("预览 {alt}"), disabled, onclick: move |_| { if disabled { return; } ontoggle.call(true); }, img { src: src.as_str(), alt: alt.as_str() } }
            if open && !disabled { div { class: "image-preview-overlay", role: "dialog", aria_modal: "true", aria_label: alt.as_str(), onclick: move |_| ontoggle.call(false),
                button { class: "btn-ghost image-preview-close", r#type: "button", aria_label: "关闭预览", onclick: move |_| ontoggle.call(false), "×" }
                img { class: "image-preview-large", src: src.as_str(), alt: alt.as_str() }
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let aria_label = aria_label.unwrap_or_else(|| "设备框架".to_string());
    let resolved_component_id =
        component_id.unwrap_or_else(|| "device-frame-switcher-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! {
        div { class: "stitch-device-frame-switcher", role: "group", aria_label, aria_disabled: if disabled { Some("true") } else { None }, "data-component-id": resolved_component_id, "data-component-type": "device-frame-switcher", "data-component-variant": variant,
            {frames.iter().map(|frame| { let value = shared_str(frame); let selected = active == *frame; rsx! { button { class: if selected { "active" } else { "" }, r#type: "button", aria_pressed: selected.to_string(), disabled, onclick: move |_| { if disabled { return; } onchange.call(value.to_string()); }, "{frame}" } } })}
        }
    }
}

/// AudioPlayer 组件。
#[component]
pub fn AudioPlayer(src: String, label: Option<String>, component_id: Option<String>) -> Element {
    let label = label.unwrap_or_else(|| "音频播放器".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "audio-player-default".to_string());
    rsx! { section { class: "stitch-audio-player", aria_label: label, "data-component-id": resolved_component_id, "data-component-type": "audio-player", "data-component-variant": "default", span { class: "field-label", "{label}" } audio { src, controls: true, preload: "metadata" } } }
}

/// VideoPlayer 组件。
#[component]
pub fn VideoPlayer(
    src: String,
    title: Option<String>,
    poster: Option<String>,
    component_id: Option<String>,
) -> Element {
    let title = title.unwrap_or_else(|| "视频播放器".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "video-player-default".to_string());
    rsx! { section { class: "stitch-video-player", aria_label: title, "data-component-id": resolved_component_id, "data-component-type": "video-player", "data-component-variant": "default", span { class: "field-label", "{title}" } video { src, poster, controls: true, preload: "metadata" } } }
}

/// QR 码。
///
/// `value` 为要编码的文本 / URL；`size` 为边长（clamp 64..512，默认 160）；
/// `aria_label` 为可访问名称。SVG 由 `qrcode` 本地生成，不接收用户 raw HTML。
#[component]
pub fn QrCode(
    value: String,
    size: Option<u32>,
    aria_label: Option<String>,
    component_id: Option<String>,
) -> Element {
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
    let resolved_component_id = component_id.unwrap_or_else(|| "qr-code-default".to_string());
    rsx! { div { class: "stitch-qr-code", aria_label, role: "img", width: size_attr.as_str(), height: size_attr, "data-component-id": resolved_component_id, "data-component-type": "qr-code", "data-component-variant": "default", if svg.is_empty() { span { class: "kpi-note", "无法生成 QR" } } else { div { class: "qr-code-svg", dangerous_inner_html: svg } } } }
}

/// PullToRefresh 组件。
#[component]
pub fn PullToRefresh(
    children: Element,
    refreshing: bool,
    onrefresh: EventHandler<MouseEvent>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let blocked = refreshing || disabled;
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if refreshing {
            "pull-to-refresh-loading".to_string()
        } else {
            "pull-to-refresh-default".to_string()
        }
    });
    let variant = if disabled {
        "disabled"
    } else if refreshing {
        "loading"
    } else {
        "default"
    };
    rsx! { section { class: "stitch-pull-to-refresh", aria_busy: refreshing.to_string(), "data-component-id": resolved_component_id, "data-component-type": "pull-to-refresh", "data-component-variant": variant, button { class: "pull-refresh-button", r#type: "button", disabled: blocked, onclick: move |evt| { if blocked { return; } onrefresh.call(evt); }, if refreshing { "刷新中…" } else { "下拉刷新 / 点击刷新" } } div { class: "pull-refresh-content", {children} } } }
}

/// SwipeAction 组件。
#[component]
pub fn SwipeAction(
    content: String,
    actions: Vec<String>,
    open: bool,
    ontoggle: EventHandler<bool>,
    onchoose: EventHandler<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if disabled {
            "swipe-action-disabled".to_string()
        } else if open {
            "swipe-action-dark".to_string()
        } else {
            "swipe-action-default".to_string()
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
        div { class: if open && !disabled { "stitch-swipe-action open" } else { "stitch-swipe-action" }, "data-component-id": resolved_component_id, "data-component-type": "swipe-action", "data-component-variant": variant,
            button { class: "swipe-action-content", r#type: "button", disabled, onclick: move |_| { if disabled { return; } ontoggle.call(!open); }, "{content}" }
            if open && !disabled {
                div { class: "swipe-action-actions",
                    {actions.iter().map(|action| {
                        let value = shared_str(action);
                        rsx! { button { r#type: "button", onclick: move |_| { if disabled { return; } onchoose.call(value.to_string()); ontoggle.call(false); }, "{action}" } }
                    })}
                }
            }
        }
    }
}
/// InfiniteScroll 组件。
#[component]
pub fn InfiniteScroll(
    items: Vec<String>,
    loading: bool,
    has_more: bool,
    onloadmore: EventHandler<MouseEvent>,
    aria_label: Option<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let aria_label = aria_label.unwrap_or_else(|| "无限滚动".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| {
        if loading {
            "infinite-scroll-loading".to_string()
        } else {
            "infinite-scroll-default".to_string()
        }
    });
    let variant = if disabled {
        "disabled"
    } else if loading {
        "loading"
    } else {
        "default"
    };
    rsx! { section { class: "stitch-infinite-scroll", aria_label, "data-component-id": resolved_component_id, "data-component-type": "infinite-scroll", "data-component-variant": variant,
    div { class: "infinite-scroll-list", {items.iter().map(|item| rsx! { p { "{item}" } })} }
    if loading { p { class: "kpi-note", "加载中…" } } else if has_more { button { class: "btn-outline", r#type: "button", disabled, onclick: move |evt| { if disabled || loading { return; } onloadmore.call(evt); }, "加载更多" } } else { p { class: "kpi-note", "已到底部" } } } }
}

/// VirtualList 组件。
#[component]
pub fn VirtualList(
    items: Vec<String>,
    item_height: Option<u32>,
    height: Option<u32>,
    scroll_top: Option<u32>,
    aria_label: Option<String>,
    component_id: Option<String>,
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
    let resolved_component_id = component_id.unwrap_or_else(|| "virtual-list-default".to_string());
    rsx! { div { class: "stitch-virtual-list", aria_label, "data-component-id": resolved_component_id, "data-component-type": "virtual-list", "data-component-variant": "default", style: format!("height:{height}px;overflow:auto;"), div { style: format!("height:{top_padding}px;") } {items[start..end].iter().enumerate().map(|(offset, item)| { let index = start + offset; rsx! { div { class: "virtual-list-item", key: "{index}", style: format!("height:{item_height}px;"), "{item}" } } })} div { style: format!("height:{bottom_padding}px;") } } }
}

/// 签名画布。
///
/// `label` 为可选标题；`onclear` 在清空时触发。
/// 清空会 remount canvas；绘制状态由外部 renderer / 调用方管理。
#[component]
pub fn Signature(
    label: Option<String>,
    onclear: Option<EventHandler<MouseEvent>>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let label = label.unwrap_or_else(|| "签名".to_string());
    let mut clear_epoch = use_signal(|| 0_u32);
    let resolved_component_id = component_id.unwrap_or_else(|| "signature-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! { section { class: "stitch-signature", aria_label: label.as_str(), "data-component-id": resolved_component_id, "data-component-type": "signature", "data-component-variant": variant,
        span { class: "field-label", "{label}" }
        for _ in 0..1 {
            canvas { key: "{clear_epoch()}", class: "signature-canvas", id: "stitch-signature", width: "320", height: "120" }
        }
        button { class: "btn-outline", r#type: "button", disabled, onclick: move |evt| {
            if disabled {
                return;
            }
            clear_epoch.set(clear_epoch() + 1);
            if let Some(onclear) = onclear { onclear.call(evt); }
        }, "清空" }
    } }
}

#[derive(Clone, Copy, PartialEq)]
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
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let alt = alt.unwrap_or_else(|| "待裁剪图片".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "cropper-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! { section { class: "stitch-cropper", aria_label: "图片裁剪", "data-component-id": resolved_component_id, "data-component-type": "cropper", "data-component-variant": variant,
        div { class: "cropper-preview", img { src, alt } div { class: "cropper-selection", style: format!("left:{}%;top:{}%;width:{}%;height:{}%;", value.x, value.y, value.width, value.height) } }
        div { class: "cropper-controls",
            {["x", "y", "width", "height"].iter().map(|field| {
                let field = (*field).to_string();
                let base = value;
                let initial = match field.as_str() { "x" => base.x.to_string(), "y" => base.y.to_string(), "width" => base.width.to_string(), _ => base.height.to_string() };
                rsx! { label { span { "{field}" } input { r#type: "number", min: "0", max: "100", value: initial, disabled, oninput: move |evt| { if disabled { return; } let Ok(v) = evt.value().parse::<f32>() else { return; }; let mut next = base; match field.as_str() { "x" => next.x = v, "y" => next.y = v, "width" => next.width = v, _ => next.height = v } onchange.call(next); } } } }
            })}
        }
    } }
}

/// Transfer 组件。
#[component]
pub fn Transfer(
    left: Vec<String>,
    right: Vec<String>,
    onmove_left: EventHandler<String>,
    onmove_right: EventHandler<String>,
    aria_label: Option<String>,
    disabled: Option<bool>,
    component_id: Option<String>,
) -> Element {
    let disabled = disabled.unwrap_or(false);
    let aria_label = aria_label.unwrap_or_else(|| "穿梭框".to_string());
    let resolved_component_id = component_id.unwrap_or_else(|| "transfer-default".to_string());
    let variant = if disabled { "disabled" } else { "default" };
    rsx! { section { class: "stitch-transfer", aria_label, "data-component-id": resolved_component_id, "data-component-type": "transfer", "data-component-variant": variant,
        div { class: "transfer-pane", h4 { "可选" } if left.is_empty() { p { class: "kpi-note", "暂无数据" } } else { ul { {left.iter().map(|item| { let value = shared_str(item); rsx! { li { span { "{item}" } button { r#type: "button", aria_label: format!("移动 {item} 到右侧"), disabled, onclick: move |_| { if disabled { return; } onmove_right.call(value.to_string()); }, "→" } } } })} } } }
        div { class: "transfer-pane", h4 { "已选" } if right.is_empty() { p { class: "kpi-note", "暂无数据" } } else { ul { {right.iter().map(|item| { let value = shared_str(item); rsx! { li { span { "{item}" } button { r#type: "button", aria_label: format!("移动 {item} 到左侧"), disabled, onclick: move |_| { if disabled { return; } onmove_left.call(value.to_string()); }, "←" } } } })} } } }
    } }
}
