use dioxus::prelude::*;

pub use ui_components::RoleBadge;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Warning,
    Error,
}

impl NoticeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Warning => "notice-warning",
            Self::Error => "notice-error",
        }
    }
}

/// 共享样式由 `service-mesh::App` 根部注入。
#[component]
pub fn Shell(title: String, subtitle: Element, nav: Element, children: Element) -> Element {
    rsx! {
        main { class: "app-shell",
            header { class: "app-header",
                div {
                    h1 { "{title}" }
                    {subtitle}
                }
                nav { class: "app-nav", {nav} }
            }
            {children}
        }
    }
}

#[component]
pub fn Notice(kind: NoticeKind, title: String, message: Option<String>) -> Element {
    let class = format!("notice {}", kind.as_str());
    rsx! {
        div { class: class,
            strong { "{title}" }
            if let Some(message) = message {
                span { class: "notice-detail", "（{message}）" }
            }
        }
    }
}

#[component]
pub fn Empty(message: String) -> Element {
    rsx! { p { class: "empty", "{message}" } }
}

#[cfg(test)]
mod tests;

/// 无业务语义的表单布局包装：登录页等表单类页面复用它以获得统一的暗色外观。
/// 共享样式由 `service-mesh::App` 根部注入。
#[component]
pub fn FormShell(title: String, subtitle: String, children: Element) -> Element {
    rsx! {
        main { class: "login-shell",
            section { class: "login-card",
                h1 { class: "login-title", "{title}" }
                p { class: "login-subtitle", "{subtitle}" }
                {children}
            }
        }
    }
}

/// 登录页布局包装（契约第 8 条 `LoginScreen`）：无业务逻辑，复用 `FormShell`。
#[component]
pub fn LoginScreen(title: String, subtitle: String, children: Element) -> Element {
    rsx! { FormShell { title, subtitle, {children} } }
}
