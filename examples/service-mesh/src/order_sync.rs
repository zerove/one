use dioxus::prelude::*;
use ui_components::{Badge, BrandMark, CommandPalette, ServerAction};

/// `one 全栈业务样板间 · 订单与同步`（desktop + tablet 768 + mobile responsive）。
/// 本地 sample 数据；不假装已接入订单 / WAL / SSE / 支付 / 快递后端。
#[component]
pub fn OrderAndSync() -> Element {
    let mut filter = use_signal(|| "all".to_string());
    let mut selected_id = use_signal(|| "ORD-8824".to_string());
    let mut tag_input = use_signal(String::new);
    let mut tags = use_signal(|| vec!["优先冷链".to_string(), "WAL 离线单".to_string()]);
    let mut server_pending = use_signal(|| false);
    let mut server_status = use_signal(|| "就绪：等待 RPC 确认".to_string());
    let mut sync_status = use_signal(|| "SQLite WAL · 2 条待同步（sample）".to_string());
    let mut palette_open = use_signal(|| false);
    let mut palette_query = use_signal(String::new);

    let current_filter = filter();
    let current_selected = selected_id();
    let selected = ORDERS
        .iter()
        .find(|order| order.id == current_selected)
        .copied()
        .unwrap_or(ORDERS[0]);
    let visible = ORDERS
        .iter()
        .filter(|order| current_filter == "all" || order.category == current_filter)
        .count();
    let total_orders = ORDERS.len();
    let pending = ORDERS
        .iter()
        .filter(|order| order.category == "pending")
        .count();
    let shipped = ORDERS
        .iter()
        .filter(|order| order.category == "shipped")
        .count();
    let pending_count = ORDERS
        .iter()
        .filter(|order| order.category == "pending")
        .count();
    let rendered_tags = tags();
    let command_items = vec![
        "同步 SQLite WAL 离线队列".to_string(),
        "切换浅色 / 深色主题".to_string(),
        selected.id.to_string(),
        selected.customer.to_string(),
    ];

    let on_sync = move |_| {
        server_pending.set(true);
        server_status.set("同步中…".to_string());
        // 真实 app 在此调用 #[server] / api-client；样板间不伪造订单同步成功。
        server_pending.set(false);
        sync_status.set("本地 sample 状态已刷新；未连接订单服务端".to_string());
        server_status.set("[not connected] 订单同步适配点".to_string());
    };
    let on_confirm = move |_| {
        server_pending.set(true);
        server_status.set("提交中…".to_string());
        server_pending.set(false);
        server_status.set("[not connected] 履约状态未写入订单服务端".to_string());
    };

    rsx! {
        main { class: "order-sync orders-shell",
            onkeydown: move |evt| {
                let key = match evt.key() { dioxus::html::Key::Character(ch) => ch.to_lowercase(), _ => String::new() };
                let modifiers = evt.modifiers();
                if key == "k" && (modifiers.contains(dioxus::html::Modifiers::CONTROL) || modifiers.contains(dioxus::html::Modifiers::META)) { evt.prevent_default(); palette_open.set(true); }
            },
            header { class: "order-header",
                BrandMark { brand: "CloudStore 履约台".to_string(), children: rsx! { Badge { label: "one-commerce".to_string() } } }
                div { class: "order-header-actions",
                    span { class: "badge", id: "sc-sync-pill", "{sync_status}" }
                    button { id: "sc-cmdk-btn", class: "btn-outline", r#type: "button", onclick: move |_| palette_open.set(true), "快速检索 ⌘K" }
                    button { id: "sc-theme-btn", class: "btn-ghost", r#type: "button", aria_label: "切换明暗模式", "☀" }
                    ServerAction { label: "立即同步 #[server]".to_string(), pending: server_pending(), success: None, onclick: Some(EventHandler::new(on_sync)) }
                }
            }
            p { class: "kpi-note", "样板间模式：展示本地 sample 数据与后端适配点，不会伪造真实订单写入/同步成功。" }

            section { class: "order-kpis",
                article { class: "card kpi", h3 { "今日订单总额" } span { class: "kpi-value", "sample" } span { class: "kpi-note", "本地 4 条样例 · 未接支付账本" } }
                article { class: "card kpi", h3 { id: "sc-queue-count", "端侧离线队列" } span { class: "kpi-value", "{pending_count} 笔" } span { class: "kpi-note", id: "sc-queue-badge", "sample WAL · 恢复自动合并适配点" } }
                article { class: "card kpi", h3 { "平均履约耗时" } span { class: "kpi-value", "n/a" } span { class: "kpi-note", "未接 SSE / SLA 后端" } }
                article { class: "card kpi", h3 { "异常待重试" } span { class: "kpi-value", "n/a" } span { class: "kpi-note", "幂等键适配点" } }
            }

            section { class: "order-split",
                article { class: "card order-pane order-list",
                    header { class: "order-pane-head",
                        div { h1 { "全栈订单队列" } p { class: "kpi-note", "点击任意行在右侧查看履约时间轴与标签。" } }
                        div { class: "kit-presets",
                            button { class: filter_class(current_filter == "all"), r#type: "button", onclick: move |_| filter.set("all".to_string()), "全部 ({total_orders})" }
                            button { class: filter_class(current_filter == "pending"), r#type: "button", onclick: move |_| filter.set("pending".to_string()), "待同步 ({pending})" }
                            button { class: filter_class(current_filter == "shipped"), r#type: "button", onclick: move |_| filter.set("shipped".to_string()), "已发货 ({shipped})" }
                        }
                    }
                    p { class: "kpi-note", "显示 {visible} / {total_orders}" }
                    div { class: "order-table-wrap",
                        if visible == 0 {
                            div { class: "empty-state",
                                h2 { "当前筛选下暂无订单" }
                                p { class: "kpi-note", "切换筛选条件查看其他订单。" }
                            }
                        } else {
                            table { class: "table",
                                thead { tr { th { "订单号" } th { "客户 / 端侧" } th { "金额" } th { "同步状态" } } }
                                tbody {
                                    {ORDERS.iter().filter(|order| current_filter == "all" || order.category == current_filter).map(|order| {
                                        let id = order.id.to_string();
                                        let active = current_selected == order.id;
                                        let class = if active { "sc-row active" } else { "sc-row" };
                                        rsx! {
                                            tr { class, key: "{order.id}", onclick: move |_| selected_id.set(id.clone()),
                                                td { class: "mono", "{order.id}" }
                                                td { "{order.customer}" }
                                                td { class: "mono", "{order.amount}" }
                                                td { Badge { label: order.status.to_string() } }
                                            }
                                        }
                                    })}
                                }
                            }
                        }
                    }
                }

                aside { class: "card order-pane order-inspector",
                    header { class: "order-pane-head",
                        div { span { class: "kpi-note", "SplitPane 详情检视" } h2 { id: "sc-detail-id", "{selected.id}" } }
                        Badge { label: selected.status.to_string() }
                    }
                    section {
                        span { class: "field-label", "履约步骤 (Steps)" }
                        ol { class: "order-steps",
                            li { class: "done", "本地落盘" }
                            li { class: "done", "风控校验" }
                            li { class: if server_pending() { "done" } else { "" }, id: "sc-step-3", "#[server] 入库" }
                            li { "快递揽收" }
                        }
                    }
                    section { class: "order-metadata",
                        p { span { "下单端" } span { id: "sc-detail-client", "{selected.client}" } }
                        p { span { "订单金额" } span { id: "sc-detail-amount", "{selected.amount}" } }
                        p { span { "幂等令牌" } span { class: "mono", "{selected.idempotent}" } }
                    }
                    section {
                        label { class: "field-label", r#for: "sc-tag-input", "履约标签 (TagInput)" }
                        div { class: "order-tag-input",
                            div { class: "prim-grid", id: "sc-tags",
                                {rendered_tags.iter().map(|tag| rsx! { Badge { label: tag.clone() } })}
                            }
                            input {
                                id: "sc-tag-input",
                                value: "{tag_input}",
                                placeholder: "输入标签按回车...",
                                oninput: move |evt| tag_input.set(evt.value()),
                                onkeydown: move |evt| {
                                    if evt.key() == dioxus::html::Key::Enter {
                                        evt.prevent_default();
                                        let value = tag_input().trim().to_string();
                                        if !value.is_empty() { tags.push(value); tag_input.set(String::new()); }
                                    }
                                },
                            }
                        }
                    }
                    footer { class: "order-actions",
                        span { class: "kpi-note", id: "sc-rpc-feedback", "{server_status}" }
                        button { id: "sc-confirm-btn", class: "btn-primary", r#type: "button", onclick: on_confirm, disabled: server_pending(), "确认履约 #[server]" }
                    }
                }
            }

            CommandPalette {
                query: palette_query(),
                items: command_items,
                open: palette_open(),
                ontoggle: move |value| palette_open.set(value),
                onquery: move |value| palette_query.set(value),
                onchoose: move |value: String| { if value.contains("同步") { server_status.set("已从 Cmd+K 请求同步".to_string()); } palette_open.set(false); },
            }
        }
    }
}

fn filter_class(active: bool) -> &'static str {
    if active {
        "kit-btn active"
    } else {
        "kit-btn"
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Order {
    id: &'static str,
    customer: &'static str,
    client: &'static str,
    amount: &'static str,
    category: &'static str,
    status: &'static str,
    idempotent: &'static str,
}

const ORDERS: &[Order] = &[
    Order {
        id: "ORD-8824",
        customer: "林微 · iOS 离线下单",
        client: "iOS 离线缓存",
        amount: "¥ 1,280",
        category: "pending",
        status: "WAL 待同步",
        idempotent: "idemp_9f3a_wal",
    },
    Order {
        id: "ORD-8823",
        customer: "陈宇 · Desktop 工作台",
        client: "Desktop 工作台",
        amount: "¥ 3,450",
        category: "shipped",
        status: "SSE 已发货",
        idempotent: "idemp_7c2d_desktop",
    },
    Order {
        id: "ORD-8822",
        customer: "周舟 · Web SSR",
        client: "Web SSR",
        amount: "¥ 640",
        category: "pending",
        status: "WAL 待同步",
        idempotent: "idemp_5b1a_web",
    },
    Order {
        id: "ORD-8821",
        customer: "赵敏 · Desktop 工作台",
        client: "Desktop 工作台",
        amount: "¥ 2,190",
        category: "shipped",
        status: "已完成",
        idempotent: "idemp_3a99_done",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_orders_filters_and_totals() {
        assert_eq!(ORDERS.len(), 4);
        assert_eq!(ORDERS.iter().filter(|o| o.category == "pending").count(), 2);
    }
}
