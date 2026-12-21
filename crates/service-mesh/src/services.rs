use api_client::HttpApiClient;
use app_shell::{Empty, Notice, NoticeKind};
use app_state::{load_services, ListState, LoadState};
use dioxus::prelude::*;
use platform::{Platform, PlatformHandle};
use shared_types::ServiceItem;
use ui_components::StatusBadge;

use crate::Pager;

const PAGE_SIZE: u32 = 9;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ViewMode {
    #[default]
    Live,
    Failed,
    #[cfg(feature = "demo")]
    Demo,
}

impl ViewMode {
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
pub fn ServicesPage() -> Element {
    let client = dioxus::hooks::use_context::<Signal<HttpApiClient>>()
        .read()
        .clone();
    let client_refresh = client.clone();
    let client_previous = client.clone();
    let client_next = client.clone();
    let state_signal = dioxus::hooks::use_signal(ListState::<ServiceItem>::default);
    let mode_signal = dioxus::hooks::use_signal(ViewMode::default);

    dioxus::hooks::use_future(move || {
        let client = client_refresh.clone();
        let state = state_signal;
        let mode = mode_signal;
        async move {
            refresh_services(client, state, mode, 0).await;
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
                refresh_services(client, state_signal, mode_signal, next_offset).await;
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
                refresh_services(client, state_signal, mode_signal, next_offset).await;
            });
        }
    };

    let platform = dioxus::hooks::use_context::<PlatformHandle>();
    let platform_label = platform.kind().label();
    rsx! {
        if mode.is_demo() {
            Notice {
                kind: NoticeKind::Warning,
                title: "演示数据".to_string(),
                message: state.warning.clone(),
            }
        }
        if mode == ViewMode::Failed {
            Notice {
                kind: NoticeKind::Error,
                title: "无法加载服务列表".to_string(),
                message: state.warning.clone().or_else(|| Some("无法连接后端。".into())),
            }
        }
        if state.state.is_loading() && state.items.is_empty() {
            Empty { message: "正在加载服务列表…".to_string() }
        } else if mode == ViewMode::Failed && state.items.is_empty() {
            Empty { message: "无法加载服务列表，请确认后端是否已启动。".to_string() }
        } else if state.total == 0 {
            Empty { message: "暂无服务。通过 POST /api/services 注册一个吧。".to_string() }
        } else {
            if state.items.is_empty() {
                Empty { message: "当前页没有数据，请返回上一页或刷新。".to_string() }
            } else {
                section { class: "service-list",
                    for service in state.items.clone() {
                        ServiceCard { key: "{service.id}", service }
                    }
                }
            }
            Pager {
                total: state.total,
                limit: state.limit,
                offset: state.offset,
                noun: "服务".to_string(),
                disabled: state.state.is_loading(),
                on_previous,
                on_next,
            }
        }
        p { class: "platform-label", "当前平台：{platform_label}" }
    }
}

#[component]
fn ServiceCard(service: ServiceItem) -> Element {
    let platforms = if service.platforms.is_empty() {
        "—".to_string()
    } else {
        service.platforms.join(" / ")
    };

    rsx! {
        article { class: "service-card",
            div { class: "card-head",
                h2 { "{service.name}" }
                StatusBadge { status: service.status }
            }
            p { class: "description", "{service.description}" }
            dl { class: "meta",
                div { dt { "分类" } dd { "{service.category}" } }
                div { dt { "平台" } dd { "{platforms}" } }
                div { dt { "延迟" } dd { "{service.latency_ms} ms" } }
                div { dt { "ID" } dd { class: "mono", "{service.id}" } }
            }
        }
    }
}

async fn refresh_services(
    client: HttpApiClient,
    mut state: Signal<ListState<ServiceItem>>,
    mut mode: Signal<ViewMode>,
    offset: u32,
) {
    let next = load_services(&client, PAGE_SIZE, offset).await;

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
                mode.set(ViewMode::Demo);
                let warning = next.warning.clone();
                let mut page = ListState::default();
                page.apply_page(crate::demo::demo_page(offset, PAGE_SIZE));
                page.warning = warning;
                state.set(page);
                return;
            }

            #[cfg(not(feature = "demo"))]
            {
                let _ = demo_transport_error;
            }
        }

        mode.set(ViewMode::Failed);
        let mut current = state.read().clone();
        current.state = LoadState::Failed;
        current.error = next.error;
        current.warning = next.warning;
        state.set(current);
        return;
    }

    mode.set(ViewMode::Live);
    state.set(next);
}
