use dioxus::prelude::*;

const BASE_CSS: &str = r#"
:root {
    color-scheme: dark;
    font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
    background: #0b1020;
    color: #e6e9f5;
}
* { box-sizing: border-box; }
body { margin: 0; }
.app-shell { max-width: 1100px; margin: 0 auto; padding: 32px 24px 64px; }
.app-header {
    display: flex; align-items: flex-end; justify-content: space-between;
    gap: 24px; margin-bottom: 22px;
}
.app-brand h1 { margin: 0 0 6px; font-size: 30px; letter-spacing: -0.02em; }
.app-subtitle { margin: 0; color: #8b93b0; font-size: 14px; }
.app-nav {
    display: flex; gap: 12px; align-items: flex-end;
}
.nav-link {
    border: none; background: transparent; color: #9aa3c2;
    padding: 8px 0 12px; font-size: 14px; cursor: pointer;
    border-bottom: 2px solid transparent; text-decoration: none;
}
.nav-link:hover { color: #e6e9f5; }
.nav-link.active { color: #e6e9f5; border-color: #dbe2ff; }
.notice {
    background: #3b2c12; border: 1px solid #7a5a1d; color: #ffd98a;
    border-radius: 12px; padding: 14px 18px; margin-bottom: 22px; line-height: 1.6;
}
.notice-error {
    background: #3d151b; border: 1px solid #7f2633; color: #fca5a5;
}
.notice-detail { color: #c9ab6a; font-size: 13px; }
.platform-label { color: #6f7899; font-size: 13px; margin-top: 14px; }
.empty { color: #8b93b0; padding: 32px 0; text-align: center; }
.service-list { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 16px; }
.service-card {
    background: linear-gradient(180deg, #151d37 0%, #111830 100%);
    border: 1px solid #242f52; border-radius: 16px; padding: 20px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25);
}
.card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
.card-head h2 { margin: 0; font-size: 18px; line-height: 1.3; }
.description { color: #9aa3c2; font-size: 14px; line-height: 1.6; min-height: 44px; }
.meta { display: grid; grid-template-columns: 1fr 1fr; gap: 12px 18px; margin: 18px 0 0; }
.meta div { display: flex; flex-direction: column; gap: 3px; }
.meta dt { color: #6f7899; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; }
.meta dd { margin: 0; font-size: 14px; }
.pager {
    display: flex; align-items: center; justify-content: center; gap: 16px;
    margin-top: 28px; color: #8b93b0; font-size: 13px;
}
.pager button {
    border: 1px solid #2b3556; background: #141b33; color: #dbe2ff;
    border-radius: 8px; padding: 8px 14px; font-size: 13px; cursor: pointer;
}
.pager button:hover:not(:disabled) { background: #1c2547; }
.pager button:disabled { opacity: 0.4; cursor: not-allowed; }
.mono {
    font-family: "JetBrains Mono", "SFMono-Regular", Consolas, monospace;
    font-size: 12px !important; color: #aab3d1;
}
.badge {
    display: inline-flex; align-items: center; border-radius: 999px;
    padding: 4px 10px; font-size: 12px; font-weight: 600; text-transform: uppercase;
    letter-spacing: 0.05em; white-space: nowrap;
}
.badge-healthy { background: #103a2a; color: #4ade80; border: 1px solid #1d6b4a; }
.badge-degraded { background: #3b2c12; color: #fbbf24; border: 1px solid #7a5a1d; }
.badge-down { background: #3d151b; color: #f87171; border: 1px solid #7f2633; }
.badge-unknown { background: #242b40; color: #a5adc9; border: 1px solid #3a4467; }
.badge-open { background: #1d2a4a; color: #93c5fd; border: 1px solid #274b8a; }
.badge-in-progress { background: #2a2118; color: #fbbf24; border: 1px solid #7a5a1d; }
.badge-resolved { background: #1a2f2d; color: #4ade80; border: 1px solid #1d6b4a; }
.badge-closed { background: #242b40; color: #a5adc9; border: 1px solid #3a4467; }
.table-wrap { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; margin-top: 18px; }
th, td { text-align: left; padding: 10px 8px; vertical-align: top; }
th { color: #6f7899; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; border-bottom: 1px solid #2b3556; }
td { border-bottom: 1px solid #1d2546; font-size: 14px; }
td.payload { max-width: 320px; word-break: break-word; }
@media (max-width: 640px) {
    .app-header { flex-direction: column; align-items: stretch; }
    .app-shell { padding: 24px 16px 48px; }
}
"#;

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

#[component]
pub fn Shell(title: String, subtitle: Element, nav: Element, children: Element) -> Element {
    rsx! {
        style { {BASE_CSS} }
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
mod tests {
    use super::*;

    #[test]
    fn notice_kind_maps_to_classes() {
        assert_eq!(NoticeKind::Warning.as_str(), "notice-warning");
        assert_eq!(NoticeKind::Error.as_str(), "notice-error");
    }
}
