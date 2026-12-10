#![allow(unreachable_code)]

mod auth;
mod component_docs;
mod demo;
mod diagnostics;
mod order_sync;
mod playground;
mod portal;
mod scaffold;
mod services;
mod templates;
mod tickets;
mod web_ui;
mod workbench;

use api_client::HttpApiClient;
use app_shell::{Empty, Shell};
use dioxus::prelude::*;
use platform::{Platform, PlatformHandle};
use services::ServicesPage;
use tickets::TicketsPage;
use ui_components::RoleBadge;

use app_state::Session;

pub use auth::{Login, LoginForm};
pub use component_docs::ComponentDocs;
pub use diagnostics::BuildDiagnostics;
pub use order_sync::OrderAndSync;
pub use playground::Playground;
pub use portal::WebPortal;
pub use scaffold::ScaffoldWizard;
pub use templates::TemplateLibrary;
pub use workbench::Workbench;

/// 会话恢复完成标记。`RequireAuth` 在恢复前不重定向，避免 `AUTH_ENABLED=0` 匿名恢复竞态。
#[derive(Clone, Copy)]
struct RestoreReady(Signal<bool>);

#[allow(unreachable_code)]
#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/login")]
    Login {},
    #[route("/")]
    Services {},
    #[route("/tickets")]
    Tickets {},
    #[route("/scaffold")]
    Scaffold {},
    #[route("/portal")]
    Portal {},
    #[route("/docs")]
    Docs {},
    #[route("/playground")]
    Playground {},
    #[route("/orders")]
    OrderAndSyncRoute {},
    #[route("/templates")]
    Templates {},
    #[route("/diagnostics")]
    Diagnostics {},
    #[route("/workbench")]
    WorkbenchPage {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    let platform = dioxus::hooks::use_context::<PlatformHandle>();

    // 共享会话与可注入 token 的客户端（`Signal` 内部可变）。
    let session = use_signal(Session::signed_out);
    let client = use_signal(HttpApiClient::load);
    let restored = use_signal(|| false);
    dioxus::hooks::use_context_provider(|| session);
    dioxus::hooks::use_context_provider(|| client);
    dioxus::hooks::use_context_provider(|| RestoreReady(restored));

    // 启动时自动从 platform 恢复 token 并 `me()`。
    dioxus::hooks::use_future(move || {
        let platform = platform.clone();
        async move { auth::restore_session(platform, session, client, restored).await }
    });

    rsx! { Router::<Route> {} }
}

/// 已登录守卫：恢复完成前不跳转；未登录重定向到 `Route::Login`。
#[component]
fn RequireAuth(children: Element) -> Element {
    let session = use_context::<Signal<Session>>();
    let restored = use_context::<RestoreReady>().0;
    let navigator = use_navigator();
    if !*restored.read() {
        return rsx! { div { class: "loading", "加载中…" } };
    }
    if !session.read().is_signed_in() {
        navigator.replace(Route::Login {});
        return rsx! {};
    }
    children
}

#[component]
fn AppNav() -> Element {
    let route = use_route::<Route>();
    let session = use_context::<Signal<Session>>();
    let client = use_context::<Signal<HttpApiClient>>();
    let platform = use_context::<PlatformHandle>();
    let navigator = use_navigator();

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
    let scaffold_class = if matches!(route, Route::Scaffold {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let orders_class = if matches!(route, Route::OrderAndSyncRoute {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let templates_class = if matches!(route, Route::Templates {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let portal_class = if matches!(route, Route::Portal {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let docs_class = if matches!(route, Route::Docs {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let playground_class = if matches!(route, Route::Playground {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let diagnostics_class = if matches!(route, Route::Diagnostics {}) {
        "nav-link active"
    } else {
        "nav-link"
    };
    let workbench_class = if matches!(route, Route::WorkbenchPage {}) {
        "nav-link active"
    } else {
        "nav-link"
    };

    let session_snapshot = session.read().clone();
    let username = session_snapshot.user.username.clone();
    let role = session_snapshot.user.role;

    let on_logout = move |_| {
        let mut session = session;
        let mut client = client;
        let platform = platform.clone();
        let navigator = navigator;
        auth::do_logout(&mut session, &mut client, &platform, &navigator);
    };

    rsx! {
        Link { class: services_class, to: Route::Services {}, "服务" }
        Link { class: tickets_class, to: Route::Tickets {}, "工单" }
        Link { class: scaffold_class, to: Route::Scaffold {}, "脚手架" }
        Link { class: portal_class, to: Route::Portal {}, "门户" }
        Link { class: docs_class, to: Route::Docs {}, "组件" }
        Link { class: playground_class, to: Route::Playground {}, "演练场" }
        Link { class: orders_class, to: Route::OrderAndSyncRoute {}, "订单" }
        Link { class: templates_class, to: Route::Templates {}, "模板" }
        Link { class: diagnostics_class, to: Route::Diagnostics {}, "诊断" }
        Link { class: workbench_class, to: Route::WorkbenchPage {}, "工作台" }
        span { class: "user-row",
            span { class: "user-name", "{username}" }
            RoleBadge { role }
            button { onclick: on_logout, "登出" }
        }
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
        RequireAuth {
            Shell {
                title: "统一服务网格控制台".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                ServicesPage {}
            }
        }
    }
}

#[component]
fn Tickets() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell {
                title: "工单视图".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                TicketsPage {}
            }
        }
    }
}

#[component]
fn Scaffold() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell {
                title: "全端工程脚手架向导".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                ScaffoldWizard {}
            }
        }
    }
}

#[component]
fn Portal() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell { title: "one Web 端门户".to_string(), subtitle, nav: rsx! { AppNav {} }, WebPortal {} }
        }
    }
}

#[component]
fn Docs() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell { title: "one 跨端组件库".to_string(), subtitle, nav: rsx! { AppNav {} }, ComponentDocs {} }
        }
    }
}

#[component]
fn PlaygroundPage() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell { title: "one Web 在线演练场".to_string(), subtitle, nav: rsx! { AppNav {} }, Playground {} }
        }
    }
}

#[component]
fn OrderAndSyncRoute() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell { title: "one 全栈业务样板间".to_string(), subtitle, nav: rsx! { AppNav {} }, OrderAndSync {} }
        }
    }
}

#[component]
fn Templates() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell {
                title: "one 全栈模板".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                TemplateLibrary {}
            }
        }
    }
}

#[component]
fn Diagnostics() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell {
                title: "构建产物与全栈性能诊断".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                BuildDiagnostics {}
            }
        }
    }
}

#[component]
fn WorkbenchPage() -> Element {
    let subtitle = rsx! { Subtitle {} };
    rsx! {
        RequireAuth {
            Shell {
                title: "one 全栈工作台".to_string(),
                subtitle,
                nav: rsx! { AppNav {} },
                Workbench {}
            }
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
        assert!(Route::static_routes().contains(&Route::Login {}));
        assert!(Route::static_routes().contains(&Route::Templates {}));
    }
}
