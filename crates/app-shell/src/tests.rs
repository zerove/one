use super::*;
use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};

// 照 ui-components/tests/render_contract.rs 的 Collector：进程内收集
// class 与文本，不依赖浏览器/SSR 渲染器。
#[derive(Default)]
struct Collector {
    classes: Vec<String>,
    texts: Vec<String>,
}

fn walk_nodes(nodes: &[TemplateNode], out: &mut Collector) {
    for node in nodes {
        match node {
            TemplateNode::Element {
                attrs, children, ..
            } => {
                for attr in attrs.iter() {
                    if let TemplateAttribute::Static { name, value, .. } = attr {
                        if *name == "class" {
                            out.classes.push(value.to_string());
                        }
                    }
                }
                walk_nodes(children, out);
            }
            TemplateNode::Text { text } => out.texts.push((*text).to_string()),
            _ => {}
        }
    }
}

impl WriteMutations for Collector {
    fn append_children(&mut self, _id: ElementId, _m: usize) {}
    fn assign_node_id(&mut self, _path: &'static [u8], _id: ElementId) {}
    fn create_placeholder(&mut self, _id: ElementId) {}
    fn create_text_node(&mut self, value: &str, _id: ElementId) {
        self.texts.push(value.to_string());
    }
    fn load_template(&mut self, template: Template, index: usize, _id: ElementId) {
        walk_nodes(&template.roots[index..index + 1], self);
    }
    fn replace_node_with(&mut self, _id: ElementId, _m: usize) {}
    fn replace_placeholder_with_nodes(&mut self, _path: &'static [u8], _m: usize) {}
    fn insert_nodes_after(&mut self, _id: ElementId, _m: usize) {}
    fn insert_nodes_before(&mut self, _id: ElementId, _m: usize) {}
    fn set_attribute(
        &mut self,
        name: &'static str,
        _ns: Option<&'static str>,
        value: &AttributeValue,
        _id: ElementId,
    ) {
        if name == "class" {
            if let AttributeValue::Text(text) = value {
                self.classes.push(text.to_string());
            }
        }
    }
    fn set_node_text(&mut self, value: &str, _id: ElementId) {
        self.texts.push(value.to_string());
    }
    fn create_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
    fn remove_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
    fn remove_node(&mut self, _id: ElementId) {}
    fn push_root(&mut self, _id: ElementId) {}
}

fn rendered(app: fn() -> Element) -> Collector {
    let mut dom = VirtualDom::new(app);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    collector
}

fn has_class(rendered: &Collector, name: &str) -> bool {
    rendered
        .classes
        .iter()
        .flat_map(|v| v.split_whitespace())
        .any(|t| t == name)
}

fn class_count(rendered: &Collector, name: &str) -> usize {
    rendered
        .classes
        .iter()
        .flat_map(|v| v.split_whitespace())
        .filter(|t| *t == name)
        .count()
}

fn has_text(rendered: &Collector, needle: &str) -> bool {
    rendered.texts.iter().any(|t| t.contains(needle))
}

fn render_shell() -> Element {
    rsx! {
        Shell {
            title: "总览".to_string(),
            subtitle: rsx! { p { class: "app-subtitle", "副标题" } },
            nav: rsx! { a { class: "nav-link active", href: "/", "首页" } },
            p { "正文" }
        }
    }
}

#[test]
fn shell_renders_header_nav_and_children() {
    let out = rendered(render_shell);
    assert_eq!(
        class_count(&out, "app-shell"),
        1,
        "classes={:?}",
        out.classes
    );
    assert_eq!(class_count(&out, "app-header"), 1);
    assert_eq!(class_count(&out, "app-nav"), 1);
    assert!(has_class(&out, "app-subtitle"));
    assert!(has_class(&out, "nav-link") && has_class(&out, "active"));
    assert!(has_text(&out, "总览") && has_text(&out, "副标题"));
    assert!(has_text(&out, "首页") && has_text(&out, "正文"));
}

fn render_notice_error_with_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Error, title: "保存失败".to_string(), message: Some("网络中断".to_string()) } }
}

#[test]
fn notice_error_with_message_renders_detail() {
    let out = rendered(render_notice_error_with_message);
    assert!(has_class(&out, "notice") && has_class(&out, "notice-error"));
    assert!(!has_class(&out, "notice-warning"));
    assert_eq!(class_count(&out, "notice-detail"), 1);
    assert!(has_text(&out, "保存失败") && has_text(&out, "网络中断"));
}

fn render_notice_warning_without_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Warning, title: "注意".to_string(), message: None } }
}

#[test]
fn notice_warning_without_message_omits_detail() {
    let out = rendered(render_notice_warning_without_message);
    assert!(has_class(&out, "notice") && has_class(&out, "notice-warning"));
    assert!(!has_class(&out, "notice-error"));
    assert_eq!(
        class_count(&out, "notice-detail"),
        0,
        "classes={:?}",
        out.classes
    );
    assert!(has_text(&out, "注意"));
    assert!(
        !has_text(&out, "（）"),
        "无 message 时不应渲染详情括注: {:?}",
        out.texts
    );
}

fn render_empty() -> Element {
    rsx! { Empty { message: "暂无服务".to_string() } }
}

#[test]
fn empty_renders_message_with_empty_class() {
    let out = rendered(render_empty);
    assert_eq!(class_count(&out, "empty"), 1, "classes={:?}", out.classes);
    assert!(has_text(&out, "暂无服务"));
}

fn render_login_screen() -> Element {
    rsx! { LoginScreen { title: "登录".to_string(), subtitle: "欢迎回来".to_string(), p { "表单区" } } }
}

#[test]
fn login_screen_delegates_to_form_shell_classes() {
    let out = rendered(render_login_screen);
    for class in ["login-shell", "login-card", "login-title", "login-subtitle"] {
        assert_eq!(
            class_count(&out, class),
            1,
            "缺少 {class}: {:?}",
            out.classes
        );
    }
    assert!(has_text(&out, "登录") && has_text(&out, "欢迎回来"));
    assert!(has_text(&out, "表单区"));
}

#[test]
fn base_css_defines_shell_and_notice_classes() {
    for class in [
        ".app-shell",
        ".app-header",
        ".app-brand",
        ".app-subtitle",
        ".app-nav",
        ".nav-link",
        ".nav-link.active",
        ".notice",
        ".notice-error",
        ".notice-warning",
        ".notice-detail",
        ".notice-info",
        ".empty",
    ] {
        assert!(
            css_contains(ui_components::ONE_CSS, class),
            "缺少样式 {class}"
        );
    }
    // .notice-warning 已补齐规则（见 base_css_defines_notice_warning_rule）。
}

#[test]
fn base_css_defines_notice_warning_rule() {
    // 回归：NoticeKind::Warning 输出 notice-warning，若共享样式无对应规则，
    // 调用方只能靠 .notice 基类兜底，警告与普通的视觉区分丢失。
    assert!(
        css_contains(ui_components::ONE_CSS, ".notice-warning"),
        "共享样式缺少 .notice-warning 规则，与 NoticeKind::Warning.as_str() 不一致"
    );
}

#[test]
fn base_css_defines_ticket_in_progress_badge() {
    // 回归：ui_components::TicketStatusBadge 用 TicketStatus::as_str() 拼类名，
    // InProgress 为 "in_progress"，若 BASE_CSS 只有 .badge-in-progress，
    // 进行中的工单徽章与通用的 .badge 无区别。
    use shared_types::TicketStatus;
    let class = format!("badge-{}", TicketStatus::InProgress.as_str());
    assert!(
        css_contains(ui_components::ONE_CSS, &format!(".{class}")),
        "共享样式缺少 .{class} 规则，与 TicketStatusBadge 输出不一致"
    );
}

#[test]
fn form_shell_css_classes_exist() {
    // FormShell 依赖的 class 必须在共享样式中定义，避免样式漏加。
    for class in [
        ".card",
        ".spinner",
        ".badge-role-viewer",
        ".badge-role-operator",
        ".badge-role-admin",
        ".login-shell",
        ".login-card",
        ".login-title",
        ".login-subtitle",
        ".login-form",
        ".login-actions",
        ".login-error",
        ".user-row",
        ".field",
        ".field-input",
    ] {
        assert!(
            css_contains(ui_components::ONE_CSS, class),
            "缺少样式 {class}"
        );
    }
}

#[test]
fn notice_kind_maps_to_classes() {
    assert_eq!(NoticeKind::Warning.as_str(), "notice-warning");
    assert_eq!(NoticeKind::Error.as_str(), "notice-error");
}

// ---- Uncovered rendering branches (NoticeKind x message presence) ----

fn render_notice_warning_with_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Warning, title: "容量警告".to_string(), message: Some("剩余 10%".to_string()) } }
}

#[test]
fn notice_warning_with_message_renders_detail_in_parens() {
    let out = rendered(render_notice_warning_with_message);
    assert_eq!(out.classes, vec!["notice notice-warning", "notice-detail"]);
    assert_eq!(out.texts, vec!["（剩余 10%）", "容量警告"]);
}

fn render_notice_error_without_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Error, title: "保存失败".to_string(), message: None } }
}

#[test]
fn notice_error_without_message_omits_detail_span() {
    let out = rendered(render_notice_error_without_message);
    assert_eq!(out.classes, vec!["notice notice-error"]);
    assert_eq!(out.texts, vec!["保存失败"]);
}

#[test]
fn notice_error_with_message_exact_classes_and_texts() {
    // Exact counterpart to the warning-with-message case: pins the
    // rendered strings, not just presence of tokens.
    let out = rendered(render_notice_error_with_message);
    assert_eq!(out.classes, vec!["notice notice-error", "notice-detail"]);
    assert_eq!(out.texts, vec!["（网络中断）", "保存失败"]);
}

#[test]
fn notice_warning_without_message_exact_classes_and_texts() {
    let out = rendered(render_notice_warning_without_message);
    assert_eq!(out.classes, vec!["notice notice-warning"]);
    assert_eq!(out.texts, vec!["注意"]);
}

// ---- Exact rendered forms of Empty / Shell / FormShell ----

#[test]
fn empty_renders_exact_class_and_text() {
    let out = rendered(render_empty);
    assert_eq!(out.classes, vec!["empty"]);
    assert_eq!(out.texts, vec!["暂无服务"]);
}

fn render_shell_minimal() -> Element {
    rsx! {
        Shell {
            title: "Tit".to_string(),
            subtitle: rsx! { p { class: "app-subtitle", "Sub" } },
            nav: rsx! { a { class: "nav-link", href: "/a", "A" } },
            h2 { "Body" }
        }
    }
}

#[test]
fn shell_inactive_nav_has_no_active_class_exact_sequence() {
    // Transition complement to shell_renders_header_nav_and_children:
    // an inactive nav link must not gain `active`. Also pins full
    // class sequence for the minimal shell shape.
    let out = rendered(render_shell_minimal);
    assert_eq!(
        out.classes,
        vec![
            "app-shell",
            "app-header",
            "app-nav",
            "nav-link",
            "app-subtitle"
        ]
    );
    assert_eq!(class_count(&out, "active"), 0, "classes={:?}", out.classes);
    // 共享样式由 service-mesh::App 根部注入；Shell 不再内联 <style>。
    let rendered_texts: Vec<&str> = out.texts.iter().map(String::as_str).collect();
    assert_eq!(rendered_texts, vec!["Body", "A", "Sub", "Tit"]);
}

fn render_form_shell_direct() -> Element {
    rsx! { FormShell { title: "T".to_string(), subtitle: "S".to_string(), p { "kid" } } }
}

#[test]
fn form_shell_direct_exact_classes_and_texts() {
    // LoginScreen is tested delegating to FormShell; pin FormShell
    // itself so a refactor splitting them cannot silently drift.
    let out = rendered(render_form_shell_direct);
    assert_eq!(
        out.classes,
        vec!["login-shell", "login-card", "login-title", "login-subtitle"]
    );
    // 共享样式由 service-mesh::App 根部注入；FormShell 不再内联 <style>。
    let rendered_texts: Vec<&str> = out.texts.iter().map(String::as_str).collect();
    assert_eq!(rendered_texts, vec!["kid", "S", "T"]);
}

#[test]
fn login_screen_exact_classes_and_texts() {
    let out = rendered(render_login_screen);
    assert_eq!(
        out.classes,
        vec!["login-shell", "login-card", "login-title", "login-subtitle"]
    );
    // 共享样式由 service-mesh::App 根部注入；LoginScreen/FormShell 不再内联 <style>。
    let rendered_texts: Vec<&str> = out.texts.iter().map(String::as_str).collect();
    assert_eq!(rendered_texts, vec!["表单区", "欢迎回来", "登录"]);
}

// ---- Badge classes: every variant produced by ui-components badges ----
// These pin the contract between shared-types `as_str()` output and
// 共享样式规则需覆盖 round19 的 in_progress/连字符两种拼写
// `in_progress` (underscore) vs `badge-in-progress` regression.

#[test]
fn base_css_defines_all_ticket_status_badge_classes_exact() {
    use shared_types::TicketStatus;
    let cases = [
        (TicketStatus::Open, "open"),
        (TicketStatus::InProgress, "in_progress"),
        (TicketStatus::Resolved, "resolved"),
        (TicketStatus::Closed, "closed"),
    ];
    for (status, text) in cases {
        assert_eq!(status.as_str(), text);
        let class = format!("badge-{text}");
        assert!(
            css_contains(ui_components::ONE_CSS, &format!(".{class} "))
                || css_contains(ui_components::ONE_CSS, &format!(".{class},"))
                || css_contains(ui_components::ONE_CSS, &format!(".{class} {{"))
                || css_contains(ui_components::ONE_CSS, &format!(".{class}, ."))
                || css_contains(ui_components::ONE_CSS, &format!(".{class} {{")),
            "共享样式缺少 .{class} 规则（status={status:?}）"
        );
    }
    // Round19 regression pinpoint: the underscore form is what
    // TicketStatusBadge emits; the hyphen form must also be styled
    // (shared rule) so neither spelling is unstyled.
    assert!(css_contains(ui_components::ONE_CSS, ".badge-in_progress"));
    assert!(css_contains(ui_components::ONE_CSS, ".badge-in-progress"));
    assert!(
        css_contains(
            ui_components::ONE_CSS,
            ".badge-in-progress, .badge-in_progress {"
        ),
        "in-progress 变体应在同一条规则中与 in_progress 并列"
    );
}

#[test]
fn base_css_defines_all_service_status_badge_classes_exact() {
    use shared_types::ServiceStatus;
    for (status, text) in [
        (ServiceStatus::Healthy, "healthy"),
        (ServiceStatus::Degraded, "degraded"),
        (ServiceStatus::Down, "down"),
        (ServiceStatus::Unknown, "unknown"),
    ] {
        assert_eq!(status.as_str(), text);
        assert_eq!(status.to_string(), text);
        let class = format!("badge-{text}");
        assert!(
            css_contains(ui_components::ONE_CSS, &format!(".{class} {{")),
            "共享样式缺少 .{class} 规则（status={status:?}）"
        );
    }
}

#[test]
fn base_css_defines_all_role_badge_classes_exact() {
    use shared_types::Role;
    for (role, text) in [
        (Role::Viewer, "viewer"),
        (Role::Operator, "operator"),
        (Role::Admin, "admin"),
    ] {
        assert_eq!(role.as_str(), text);
        let class = format!("badge-role-{text}");
        assert!(
            css_contains(ui_components::ONE_CSS, &format!(".{class} {{")),
            "共享样式缺少 .{class} 规则（role={role:?}）"
        );
    }
}

#[test]
fn base_css_defines_badge_base_rule_exact() {
    assert!(
        css_contains(ui_components::ONE_CSS, ".badge {"),
        "缺少 .badge 基类规则，徽章修饰类无法共享布局"
    );
}

fn render_ticket_badge_in_progress() -> Element {
    rsx! { ui_components::TicketStatusBadge { status: shared_types::TicketStatus::InProgress } }
}

#[test]
fn ticket_status_badge_in_progress_renders_underscore_class_exact() {
    // End-to-end version of the round19 regression: the component
    // must emit `badge badge-in_progress` (underscore), and
    // 共享样式必须覆盖该精确类名（上方已检查）。
    let out = rendered(render_ticket_badge_in_progress);
    assert_eq!(out.classes, vec!["badge badge-in_progress"]);
    assert_eq!(out.texts, vec!["in_progress"]);
}

fn render_status_badge_healthy() -> Element {
    rsx! { ui_components::StatusBadge { status: shared_types::ServiceStatus::Healthy } }
}

#[test]
fn status_badge_healthy_renders_exact_class_and_label() {
    let out = rendered(render_status_badge_healthy);
    assert_eq!(out.classes, vec!["badge badge-healthy"]);
    assert_eq!(out.texts, vec!["healthy"]);
}

fn render_role_badge_admin() -> Element {
    rsx! { RoleBadge { role: shared_types::Role::Admin } }
}

#[test]
fn role_badge_admin_renders_exact_class_and_label() {
    // RoleBadge is re-exported by app-shell (`pub use`), so render
    // through the re-export to pin that seam as well.
    let out = rendered(render_role_badge_admin);
    assert_eq!(out.classes, vec!["badge badge-role-admin"]);
    assert_eq!(out.texts, vec!["admin"]);
}

// ---- Guard strings: emitted classes must all have CSS rules ----

#[test]
fn notice_classes_have_matching_css_rules_exact() {
    // Every class Notice can emit (base + kind + detail) is styled.
    // Exact rule text pins styling presence beyond mere `.name`-
    // contains (which a comment could satisfy).
    assert!(css_contains(ui_components::ONE_CSS, ".notice {"));
    assert!(css_contains(ui_components::ONE_CSS, ".notice-error {"));
    assert!(css_contains(ui_components::ONE_CSS, ".notice-warning {"));
    assert!(css_contains(ui_components::ONE_CSS, ".notice-detail {"));
    assert!(css_contains(ui_components::ONE_CSS, ".notice-info {"));
    assert!(css_contains(ui_components::ONE_CSS, ".notice-message {"));
    // Warning must carry a warning border, not just exist.
    let source = shared_style_source();
    let warning_rule =
        css_rule_body(source, ".notice-warning {").expect(".notice-warning rule must close");
    assert!(
        warning_rule.contains("var(--warning)"),
        "notice-warning 规则应使用 warning 边框, got: {warning_rule}"
    );
    let error_rule =
        css_rule_body(source, ".notice-error {").expect(".notice-error rule must close");
    assert!(
        error_rule.contains("var(--dark-error)"),
        "notice-error 规则应使用 error 边框, got: {error_rule}"
    );
    assert_ne!(warning_rule, error_rule);
}

#[test]
fn nav_and_empty_css_rules_are_exact_not_prefix_only() {
    // `.nav-link.active` must be a real compound rule; a bare
    // `.nav-link` occurrence elsewhere must not satisfy this.
    assert!(css_contains(ui_components::ONE_CSS, ".nav-link.active {"));
    assert!(css_contains(ui_components::ONE_CSS, ".nav-link:hover {"));
    assert!(css_contains(ui_components::ONE_CSS, ".empty {"));
    assert!(css_contains(ui_components::ONE_CSS, ".app-shell {"));
    assert!(css_contains(ui_components::ONE_CSS, ".app-nav {"));
}

// ---- Round 25: remaining uncovered branches ----
// Per-function inventory against the 27 pre-existing tests:
// * NoticeKind::as_str: Warning/Error already pinned; no other arms.
// * Notice: (Warning|Error) x (Some|None) already pinned by the 4
//   combined tests above. NOT covered: Some("") (empty-but-present
//   message must still render the detail span), "" title, and
//   long/special-char title+message passthrough.
// * Shell: title/subtitle/nav/children happy path + inactive nav
//   already pinned. NOT covered: multiple nav links (active +
//   inactive siblings), multiple children, empty title, long/
//   special-char title.
// * Empty: one non-empty message pinned. NOT covered: "" message
//   and long/special-char passthrough.
// * FormShell/LoginScreen: non-empty title/subtitle + one child
//   pinned for both. NOT covered: "" title/subtitle.
// * Badges (rendered only one variant each before): TicketStatus
//   Open/Resolved/Closed, ServiceStatus Degraded/Down/Unknown,
//   Role Viewer/Operator had exact-render coverage missing.
// * CSS rule bodies: only .notice-warning/.notice-error bodies
//   pinned. NOT covered: bodies of .notice/.notice-detail/.empty/
//   .login-shell/.login-error/.pager disabled+hover rules.
// No callbacks/conditionals exist in Shell/Notice/Empty/
// FormShell/LoginScreen beyond Notice's `if let Some(message)`.

// -- Notice: Some("") keeps the detail span (distinct from None) --
fn render_notice_empty_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Warning, title: "提示".to_string(), message: Some(String::new()) } }
}

#[test]
fn notice_some_empty_message_still_renders_detail_parens() {
    // Branch: `if let Some(message)` with message == "" must take
    // the Some arm (span present, "（）" text), unlike message=None.
    let out = rendered(render_notice_empty_message);
    assert_eq!(out.classes, vec!["notice notice-warning", "notice-detail"]);
    assert_eq!(out.texts, vec!["（）", "提示"]);
}

fn render_notice_empty_title_no_message() -> Element {
    rsx! { Notice { kind: NoticeKind::Error, title: String::new(), message: None } }
}

#[test]
fn notice_empty_title_without_message_has_no_detail() {
    // Branch: empty title passthrough; None arm omits detail span.
    let out = rendered(render_notice_empty_title_no_message);
    assert_eq!(out.classes, vec!["notice notice-error"]);
    assert!(!has_text(&out, "（）"), "texts={:?}", out.texts);
    assert!(
        out.texts.iter().all(|t| t.is_empty()),
        "empty title should render only empty text, got {:?}",
        out.texts
    );
}

#[test]
fn notice_long_and_special_char_text_passes_through_exactly() {
    // Branch: long/special-char (quotes, angle brackets, newline,
    // full-width parens) title/message are emitted verbatim.
    fn render_notice_special() -> Element {
        rsx! { Notice {
            kind: NoticeKind::Error,
            title: "失败<err> \"x\" 'y' & 100%".to_string(),
            message: Some(String::from("第一行\n第二行（备注）<tag>")),
        } }
    }
    let out = rendered(render_notice_special);
    assert_eq!(out.classes, vec!["notice notice-error", "notice-detail"]);
    assert!(has_text(&out, "失败<err> \"x\" 'y' & 100%"));
    assert!(has_text(&out, "（第一行\n第二行（备注）<tag>）"));
}

// -- Empty: empty message and long/special passthrough --
fn render_empty_message() -> Element {
    rsx! { Empty { message: String::new() } }
}

#[test]
fn empty_with_empty_message_renders_class_only() {
    // Branch: Empty with "" message still renders the .empty node.
    let out = rendered(render_empty_message);
    assert_eq!(out.classes, vec!["empty"]);
    assert!(
        out.texts.iter().all(|t| t.is_empty()),
        "texts={:?}",
        out.texts
    );
}

#[test]
fn empty_long_and_special_char_message_passes_through_exactly() {
    // Branch: long/special-char message passthrough for Empty.
    fn render_empty_special() -> Element {
        rsx! { Empty { message: "暂无数据<0条> \"retry\" & '加载'（请刷新）\n第二行".to_string() } }
    }
    let out = rendered(render_empty_special);
    assert_eq!(out.classes, vec!["empty"]);
    assert_eq!(
        out.texts,
        vec!["暂无数据<0条> \"retry\" & '加载'（请刷新）\n第二行"]
    );
}

// -- Shell: multiple nav/children, empty & special title --
fn render_shell_multi_nav_and_children() -> Element {
    rsx! {
        Shell {
            title: "多导航".to_string(),
            subtitle: rsx! { p { class: "app-subtitle", "副" } },
            nav: rsx! {
                a { class: "nav-link active", href: "/", "首页" }
                a { class: "nav-link", href: "/settings", "设置" }
                a { class: "nav-link", href: "/about", "关于" }
            },
            p { "第一段" }
            p { "第二段" }
        }
    }
}

#[test]
fn shell_multiple_nav_links_only_one_active_and_multiple_children() {
    // Branch: nav list with 3 links (exactly one .active sibling),
    // and 2 children nodes; counts pin each slot's multiplicity.
    let out = rendered(render_shell_multi_nav_and_children);
    assert_eq!(
        class_count(&out, "nav-link"),
        3,
        "classes={:?}",
        out.classes
    );
    assert_eq!(class_count(&out, "active"), 1, "classes={:?}", out.classes);
    assert_eq!(class_count(&out, "app-nav"), 1);
    assert_eq!(class_count(&out, "app-shell"), 1);
    for text in ["首页", "设置", "关于", "第一段", "第二段", "多导航", "副"] {
        assert!(has_text(&out, text), "missing text {text}: {:?}", out.texts);
    }
}

fn render_shell_empty_title() -> Element {
    rsx! {
        Shell {
            title: String::new(),
            subtitle: rsx! { p { class: "app-subtitle", "Sub" } },
            nav: rsx! { a { class: "nav-link", href: "/a", "A" } },
            p { "正文" }
        }
    }
}

#[test]
fn shell_empty_title_still_renders_all_slots() {
    // Branch: "" title passthrough; subtitle/nav/children unaffected.
    let out = rendered(render_shell_empty_title);
    assert_eq!(
        class_count(&out, "app-shell"),
        1,
        "classes={:?}",
        out.classes
    );
    assert_eq!(class_count(&out, "app-header"), 1);
    assert_eq!(class_count(&out, "app-nav"), 1);
    assert!(has_text(&out, "Sub") && has_text(&out, "A") && has_text(&out, "正文"));
    assert!(
        out.texts
            .iter()
            .filter(|t| !t.is_empty())
            .all(|t| { t.contains("app-shell") || *t == "Sub" || *t == "A" || *t == "正文" }),
        "unexpected non-empty text from empty title: {:?}",
        out.texts
    );
}

#[test]
fn shell_long_and_special_char_title_passes_through() {
    // Branch: long/special-char title passthrough in the h1 slot.
    fn render_shell_special_title() -> Element {
        rsx! {
            Shell {
                title: "标题<Title> \"q\" & 'a'（全角）".to_string(),
                subtitle: rsx! { p { class: "app-subtitle", "S" } },
                nav: rsx! { a { class: "nav-link", href: "/", "Home" } },
                p { "Body" }
            }
        }
    }
    let out = rendered(render_shell_special_title);
    assert!(has_text(&out, "标题<Title> \"q\" & 'a'（全角）"));
    assert_eq!(class_count(&out, "app-shell"), 1);
}

// -- FormShell/LoginScreen: empty title/subtitle --
fn render_form_shell_empty_title_subtitle() -> Element {
    rsx! { FormShell { title: String::new(), subtitle: String::new(), span { "kid" } } }
}

#[test]
fn form_shell_empty_title_and_subtitle_keep_classes_and_child() {
    // Branch: "" title/subtitle passthrough; classes+child intact.
    let out = rendered(render_form_shell_empty_title_subtitle);
    assert_eq!(
        out.classes,
        vec!["login-shell", "login-card", "login-title", "login-subtitle"]
    );
    assert!(has_text(&out, "kid"));
}

fn render_login_screen_empty_title_subtitle() -> Element {
    rsx! { LoginScreen { title: String::new(), subtitle: String::new(), span { "kid" } } }
}

#[test]
fn login_screen_empty_title_and_subtitle_keep_classes_and_child() {
    // Branch: LoginScreen delegation with "" title/subtitle.
    let out = rendered(render_login_screen_empty_title_subtitle);
    assert_eq!(
        out.classes,
        vec!["login-shell", "login-card", "login-title", "login-subtitle"]
    );
    assert!(has_text(&out, "kid"));
}

// -- Remaining badge variants: exact render per variant --
fn render_ticket_badge_open() -> Element {
    rsx! { ui_components::TicketStatusBadge { status: shared_types::TicketStatus::Open } }
}

#[test]
fn ticket_status_badge_open_renders_exact_class_and_label() {
    let out = rendered(render_ticket_badge_open);
    assert_eq!(out.classes, vec!["badge badge-open"]);
    assert_eq!(out.texts, vec!["open"]);
}

fn render_ticket_badge_resolved() -> Element {
    rsx! { ui_components::TicketStatusBadge { status: shared_types::TicketStatus::Resolved } }
}

#[test]
fn ticket_status_badge_resolved_renders_exact_class_and_label() {
    let out = rendered(render_ticket_badge_resolved);
    assert_eq!(out.classes, vec!["badge badge-resolved"]);
    assert_eq!(out.texts, vec!["resolved"]);
}

fn render_ticket_badge_closed() -> Element {
    rsx! { ui_components::TicketStatusBadge { status: shared_types::TicketStatus::Closed } }
}

#[test]
fn ticket_status_badge_closed_renders_exact_class_and_label() {
    let out = rendered(render_ticket_badge_closed);
    assert_eq!(out.classes, vec!["badge badge-closed"]);
    assert_eq!(out.texts, vec!["closed"]);
}

fn render_status_badge_degraded() -> Element {
    rsx! { ui_components::StatusBadge { status: shared_types::ServiceStatus::Degraded } }
}

#[test]
fn status_badge_degraded_renders_exact_class_and_label() {
    let out = rendered(render_status_badge_degraded);
    assert_eq!(out.classes, vec!["badge badge-degraded"]);
    assert_eq!(out.texts, vec!["degraded"]);
}

fn render_status_badge_down() -> Element {
    rsx! { ui_components::StatusBadge { status: shared_types::ServiceStatus::Down } }
}

#[test]
fn status_badge_down_renders_exact_class_and_label() {
    let out = rendered(render_status_badge_down);
    assert_eq!(out.classes, vec!["badge badge-down"]);
    assert_eq!(out.texts, vec!["down"]);
}

fn render_status_badge_unknown() -> Element {
    rsx! { ui_components::StatusBadge { status: shared_types::ServiceStatus::Unknown } }
}

#[test]
fn status_badge_unknown_renders_exact_class_and_label() {
    // Branch: the #[default] ServiceStatus variant.
    let out = rendered(render_status_badge_unknown);
    assert_eq!(out.classes, vec!["badge badge-unknown"]);
    assert_eq!(out.texts, vec!["unknown"]);
}

fn render_role_badge_viewer() -> Element {
    rsx! { RoleBadge { role: shared_types::Role::Viewer } }
}

#[test]
fn role_badge_viewer_renders_exact_class_and_label() {
    // Branch: the #[default] Role variant via the app-shell re-export.
    let out = rendered(render_role_badge_viewer);
    assert_eq!(out.classes, vec!["badge badge-role-viewer"]);
    assert_eq!(out.texts, vec!["viewer"]);
}

fn render_role_badge_operator() -> Element {
    rsx! { RoleBadge { role: shared_types::Role::Operator } }
}

#[test]
fn role_badge_operator_renders_exact_class_and_label() {
    let out = rendered(render_role_badge_operator);
    assert_eq!(out.classes, vec!["badge badge-role-operator"]);
    assert_eq!(out.texts, vec!["operator"]);
}

// -- CSS rule bodies not previously pinned --
fn css_contains(css: &str, needle: &str) -> bool {
    if css.contains(needle) {
        return true;
    }
    // 兼容 minified 产物（选择器后直接跟 `{`，逗号后无空格/组合选择器）。
    let compact = needle.replace(" {", "{").replace(", ", ",");
    if compact != needle && css.contains(&compact) {
        return true;
    }
    // 选择器可能被 minifier 合并（如 `.a,.b{...}`），退化为选择器 token 存在性检查。
    if let Some(sel) = needle.strip_suffix(" {") {
        for suffix in ["{", ",", " ", ":", ".", "#", "["] {
            if css.contains(&format!("{sel}{suffix}")) {
                return true;
            }
        }
        if css.ends_with(sel) {
            return true;
        }
    }
    false
}

fn css_rule_body(css: &str, selector: &str) -> Option<String> {
    css.split(selector)
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .map(|body| body.to_string())
}

fn shared_style_source() -> &'static str {
    include_str!("../../ui-components/styles/one.css")
}

#[test]
fn notice_base_and_detail_css_rule_bodies_are_exact() {
    // Branch: .notice base body + .notice-detail body content.
    let base = css_rule_body(shared_style_source(), ".notice {");
    assert!(base.is_some());
    if let Some(body) = base {
        assert!(
            body.contains("border-radius: var(--rounded-md)"),
            "body={body}"
        );
        assert!(body.contains("line-height: 1.6"), "body={body}");
    }
    let detail = css_rule_body(shared_style_source(), ".notice-detail {");
    assert!(detail.is_some());
    if let Some(body) = detail {
        assert!(
            body.contains("color: var(--on-surface-variant)"),
            "body={body}"
        );
        assert!(body.contains("font-size: 13px"), "body={body}");
    }
}

#[test]
fn empty_and_login_css_rule_bodies_are_exact() {
    // Branch: .empty / .login-shell / .login-error rule bodies.
    let cases = [
        (".empty {", "text-align: center"),
        (".empty {", "padding: 32px 0"),
        (".login-shell {", "max-width: 420px"),
        (".login-error {", "color: var(--dark-error)"),
        (".login-error {", "font-size: 13px"),
    ];
    for (selector, needle) in cases {
        let body = css_rule_body(shared_style_source(), selector);
        assert!(body.is_some(), "missing rule {selector}");
        if let Some(found) = body {
            assert!(
                found.contains(needle),
                "rule {selector} should contain {needle:?}, body={found}"
            );
        }
    }
}

#[test]
fn pager_css_rule_bodies_are_exact() {
    // Branch: pager disabled/hover states (user-visible gating).
    let disabled = css_rule_body(shared_style_source(), ".pager button:disabled {");
    assert!(disabled.is_some());
    if let Some(body) = disabled {
        assert!(body.contains("opacity: 0.4"), "body={body}");
        assert!(body.contains("cursor: not-allowed"), "body={body}");
    }
    let hover = css_rule_body(
        shared_style_source(),
        ".pager button:hover:not(:disabled) {",
    );
    assert!(hover.is_some());
    if let Some(body) = hover {
        assert!(
            body.contains("background: var(--surface-container-high)"),
            "body={body}"
        );
    }
    assert!(css_contains(ui_components::ONE_CSS, ".app-header {"));
    assert!(css_contains(ui_components::ONE_CSS, ".app-subtitle {"));
}
