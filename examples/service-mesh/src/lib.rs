#![allow(unreachable_code)]

mod demo;
mod services;
mod tickets;

use api_client::HttpApiClient;
use app_shell::{Empty, Shell};
use dioxus::prelude::*;
use platform::{Platform, PlatformHandle};
use services::ServicesPage;
use tickets::TicketsPage;

#[allow(unreachable_code)]
#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/")]
    Services {},
    #[route("/tickets")]
    Tickets {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    dioxus::hooks::use_context_provider(HttpApiClient::load);
    rsx! { Router::<Route> {} }
}

#[component]
fn AppNav() -> Element {
    let route = use_route::<Route>();
    let services_class = if matches!(route, Route::Services {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let tickets_class = if matches!(route, Route::Tickets {}) {
        "nav-link active"
    } else {
        "nav-link"
    };

    rsx! {
        Link { class: services_class, to: Route::Services {}, "服务" }
        Link { class: tickets_class, to: Route::Tickets {}, "工单" }
    }
}

#[component]
fn Subtitle() -> Element {
    let platform = dioxus::hooks::use_context::<PlatformHandle>();
    let platform_kind = platform.kind().label();
    rsx! { p { class: "app-subtitle", "Rust · Dioxus 0.7 · Axum · SQLite · {platform_kind}" } }
}

#[component]
fn Services() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        Shell {
            title: "统一服务网格控制台".to_string(),
            subtitle,
            nav: rsx! { AppNav {} },
            ServicesPage {}
        }
    }
}

#[component]
fn Tickets() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        Shell {
            title: "工单视图".to_string(),
            subtitle,
            nav: rsx! { AppNav {} },
            TicketsPage {}
        }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    if segments.is_empty() {
        return rsx! {};
    }
    let path = format!("/{}", segments.join("/"));

    rsx! {
        Shell {
            title: "页面未找到".to_string(),
            subtitle: rsx! { Subtitle {} },
            nav: rsx! { AppNav {} },
            Empty { message: format!("路径 {path} 不存在。") }
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[component]
fn Pager(
    total: u64,
    limit: u32,
    offset: u32,
    noun: String,
    disabled: bool,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    let page_number = offset / limit.max(1) + 1;
    let page_count = ((total + u64::from(limit) - 1) / u64::from(limit).max(1)).max(1) as u32;
    let has_previous = offset > 0;
    let has_next = u64::from(offset + limit) < total;

    rsx! {
        nav { class: "pager",
            button {
                disabled: disabled || !has_previous,
                onclick: move |_| on_previous.call(()),
                "上一页"
            }
            span { "共 {total} 个{noun} · 第 {page_number}/{page_count} 页" }
            button {
                disabled: disabled || !has_next,
                onclick: move |_| on_next.call(()),
                "下一页"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_static_paths_parse() {
        assert!(Route::static_routes().contains(&Route::Services {}));
        assert!(Route::static_routes().contains(&Route::Tickets {}));
    }
}
