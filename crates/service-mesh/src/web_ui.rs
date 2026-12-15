use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum WebTab {
    Portal,
    Playground,
    Docs,
    Templates,
    Diagnostics,
}

#[component]
pub fn WebSubnav(active: WebTab) -> Element {
    let item = |tab: WebTab, href: &'static str, label: &'static str| {
        let class = if active == tab {
            "web-portal-nav-link active"
        } else {
            "web-portal-nav-link"
        };
        rsx! { a { class, href, "{label}" } }
    };
    rsx! {
        nav { class: "web-subnav", aria_label: "Web 页面导航",
            {item(WebTab::Portal, "/portal", "首页概览")}
            {item(WebTab::Playground, "/playground", "在线演练场")}
            {item(WebTab::Docs, "/docs", "组件文档")}
            {item(WebTab::Templates, "/templates", "全栈模板")}
            {item(WebTab::Diagnostics, "/diagnostics", "构建诊断")}
        }
    }
}
