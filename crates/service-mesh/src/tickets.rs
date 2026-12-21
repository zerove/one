use api_client::HttpApiClient;
use app_shell::{Empty, Notice, NoticeKind};
use app_state::{load_tickets, ListState, LoadState};
use dioxus::prelude::*;
use platform::{Platform, PlatformHandle};
use shared_types::ServiceTicket;
use ui_components::TicketStatusBadge;

use crate::Pager;

const PAGE_SIZE: u32 = 9;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Live,
    Failed,
    #[cfg(feature = "demo")]
    Demo,
}

impl Mode {
    #[cfg(feature = "demo")]
    fn is_demo(&self) -> bool {
        matches!(self, Self::Demo)
    }
    #[cfg(not(feature = "demo"))]
    fn is_demo(&self) -> bool {
        false
    }
}

#[component]
pub fn TicketsPage() -> Element {
    let client = dioxus::hooks::use_context::<Signal<HttpApiClient>>()
        .read()
        .clone();
    let client_refresh = client.clone();
    let client_previous = client.clone();
    let client_next = client.clone();
    let state_signal = dioxus::hooks::use_signal(ListState::<ServiceTicket>::default);
    let mode_signal = dioxus::hooks::use_signal(Mode::default);

    dioxus::hooks::use_future(move || {
        let client = client_refresh.clone();
        let state = state_signal;
        let mode = mode_signal;
        async move {
            refresh_tickets(client, state, mode, 0).await;
        }
    });

    let state = state_signal.read();
    let mode = mode_signal();

    let on_previous = move |_| {
        let current = state_signal.read().offset;
        if current >= PAGE_SIZE {
            let next_offset = current.saturating_sub(PAGE_SIZE);
            let client = client_previous.clone();
            spawn(async move {
                refresh_tickets(client, state_signal, mode_signal, next_offset).await;
            });
        }
    };
    let on_next = move |_| {
        let current = state_signal.read();
        let next_offset = current.offset + PAGE_SIZE;
        if u64::from(next_offset) < current.total {
            drop(current);
            let client = client_next.clone();
            spawn(async move {
                refresh_tickets(client, state_signal, mode_signal, next_offset).await;
            });
        }
    };

    let platform = dioxus::hooks::use_context::<PlatformHandle>();
    let platform_label = platform.kind().label();
    rsx! {
        if mode.is_demo() {
            Notice {
                kind: NoticeKind::Warning,
                title: "演示工单".to_string(),
                message: state.warning.clone(),
            }
        }
        if mode == Mode::Failed {
            Notice {
                kind: NoticeKind::Error,
                title: "无法加载工单列表".to_string(),
                message: state.warning.clone().or_else(|| Some("无法连接后端。".into())),
            }
        }
        if state.state.is_loading() && state.items.is_empty() {
            Empty { message: "正在加载工单列表…".to_string() }
        } else if mode == Mode::Failed && state.items.is_empty() {
            Empty { message: "无法加载工单列表，请确认后端是否已启动。".to_string() }
        } else if state.total == 0 {
            Empty { message: "暂无工单。".to_string() }
        } else {
            if state.items.is_empty() {
                Empty { message: "当前页没有工单，请返回上一页或刷新。".to_string() }
            } else {
                section { class: "table-wrap",
                    table {
                        thead {
                            tr { th { "ID" } th { "服务" } th { "状态" } th { "内容" } th { "创建时间" } }
                        }
                        tbody {
                            for ticket in state.items.clone() {
                                tr {
                                    td { class: "mono", "{ticket.ticket_id}" }
                                    td { class: "mono", "{ticket.service_id}" }
                                    td { TicketStatusBadge { status: ticket.status } }
                                    td { class: "payload", "{ticket.payload}" }
                                    td { class: "mono", "{ticket.created_at}" }
                                }
                            }
                        }
                    }
                }
            }
            Pager {
                total: state.total,
                limit: state.limit,
                offset: state.offset,
                noun: "工单".to_string(),
                disabled: state.state.is_loading(),
                on_previous,
                on_next,
            }
        }
        p { class: "platform-label", "当前平台：{platform_label}" }
    }
}

async fn refresh_tickets(
    client: HttpApiClient,
    mut state: Signal<ListState<ServiceTicket>>,
    mut mode: Signal<Mode>,
    offset: u32,
) {
    let next = load_tickets(&client, PAGE_SIZE, offset).await;

    #[cfg(feature = "demo")]
    let demo_transport_error = next.state.is_failed()
        && next
            .error
            .as_ref()
            .is_some_and(|error| error.is_transport());
    #[cfg(not(feature = "demo"))]
    let demo_transport_error = false;

    if next.state.is_failed() {
        // 401 自动登出并回到登录页。
        if next
            .error
            .as_ref()
            .is_some_and(|error| error.is_unauthorized())
        {
            crate::auth::force_logout_on_unauthorized();
        }
        if demo_transport_error {
            #[cfg(feature = "demo")]
            {
                mode.set(Mode::Demo);
                let warning = next.warning.clone();
                let mut page = ListState::default();
                page.apply_page(crate::demo::demo_tickets_page(offset, PAGE_SIZE));
                page.warning = warning;
                state.set(page);
                return;
            }

            #[cfg(not(feature = "demo"))]
            {
                let _ = demo_transport_error;
            }
        }

        mode.set(Mode::Failed);
        let mut current = state.read().clone();
        current.state = LoadState::Failed;
        current.error = next.error;
        current.warning = next.warning;
        state.set(current);
        return;
    }

    mode.set(Mode::Live);
    state.set(next);
}
