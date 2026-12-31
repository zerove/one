//! 共享 Tailwind 产物契约：确保入库的 one.css 可被三端内联加载且包含关键类。

/// 入库共享样式非空，且包含三端组件依赖的关键选择器。
#[test]
fn one_css_is_non_empty_and_contains_key_selectors() {
    let css = ui_components::ONE_CSS;
    assert!(!css.is_empty(), "ONE_CSS 不应为空");

    // daisyUI 基础组件类。
    assert!(css.contains(".btn"), "应包含 daisyUI .btn");
    assert!(
        css.contains(".btn-danger"),
        "应包含共享 Button danger 语义类"
    );
    // P1 按钮域：共享产物需包含核心 btn-* 语义规则（从 BASE_CSS 复制迁入）。
    for selector in [
        ".btn-primary",
        ".btn-outline",
        ".btn-ghost",
        ".btn-icon",
        ".btn-sm",
        ".btn-lg",
    ] {
        assert!(
            css.contains(selector),
            "应包含共享 Button 语义类 {selector}"
        );
    }
    // P1 notice 域：共享产物需包含 notice 语义规则（从 BASE_CSS 复制迁入）。
    for selector in [
        ".notice",
        ".notice-error",
        ".notice-warning",
        ".notice-info",
        ".notice-message",
        ".notice-detail",
    ] {
        assert!(
            css.contains(selector),
            "应包含共享 Notice 语义类 {selector}"
        );
    }
    // P1 基础/表单/登录域：共享产物需包含关键语义规则（从 BASE_CSS 复制迁入）。
    for selector in [
        ".card",
        ".spinner",
        ".field",
        ".field-input",
        ".field-label",
        ".field-error",
        ".field-description",
        ".form-field-message",
        ".form-field-error",
        ".form-field-disabled",
        ".field.stitch-select",
        ".stitch-select-multiple",
        ".stitch-select-multiple-option",
        ".stitch-checkbox",
        ".checkbox-label",
        ".checkbox-text",
        ".radio-label",
        ".radio-text",
        ".toggle-label",
        ".toggle-description",
        ".stitch-otp-input",
        ".otp-slot",
        ".stitch-tag-input",
        ".tag-list",
        ".tag-input-row",
        ".stitch-tag",
        ".login-shell",
        ".badge-role-admin",
        ".badge-in_progress",
        ".empty",
        ".empty-title",
        ".empty-detail",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1 布局/导航/列表/分页/表格域：共享产物需包含关键语义规则（从 BASE_CSS 复制迁入）。
    for selector in [
        ".app-shell",
        ".app-header",
        ".app-nav",
        ".nav-link.active",
        ".service-list",
        ".pager",
        ".table-wrap",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1 scaffold/workbench 域：共享产物需包含关键语义规则（从 BASE_CSS 复制迁入）。
    for selector in [
        ".scaffold-shell",
        ".scaffold-side",
        ".wb-root",
        ".wb-grid",
        ".command-bar",
        ".terminal",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1b overlay/nav shell：缺失语义类最小定义（防回退为未解析类名）。
    for selector in [
        ".modal-head",
        ".modal-body",
        ".modal-actions",
        ".stitch-confirm-dialog",
        ".command-palette",
        ".code-block-shell",
        ".stitch-page-header",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1b data/feedback 语义类：补齐缺失定义。
    for selector in [
        ".result-body",
        ".result-actions",
        ".pull-refresh-content",
        ".stitch-steps",
        ".step-number",
        ".step-label",
        ".stitch-segmented-control",
        ".stitch-table-empty",
        ".tree-root",
        ".stitch-tab-label",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1b form-advanced 语义类：补齐缺失定义。
    for selector in [
        ".stitch-number-input",
        ".stitch-combobox",
        ".stitch-combobox-toggle",
        ".stitch-rating",
        ".stitch-search-bar",
        ".stitch-password-strength-meter",
        ".stitch-password-strength-fill",
        ".password-strength-checks",
        ".stitch-kbd",
        ".kbd-separator",
        ".stitch-stepper-input",
    ] {
        assert!(css.contains(selector), "应包含共享语义类 {selector}");
    }
    // P1b 动态语义类：覆盖 format!() 产出的关键变体。
    for selector in [
        ".stitch-result",
        ".result-success",
        ".result-error",
        ".toast-success",
        ".toast-error",
        ".stitch-password-strength",
        ".password-strength-weak",
        ".password-strength-strong",
        ".stitch-modal-sm",
        ".stitch-modal-lg",
        ".banner-info",
        ".verification-failed",
        ".trend-up",
        ".trend-flat",
        ".sync-idle",
        ".markdown-heading-1",
    ] {
        assert!(css.contains(selector), "应包含动态语义类 {selector}");
    }

    // 组件使用的 Tailwind 工具类（连字符，无需 CSS 转义）。
    assert!(
        css.contains(".bg-light-surface-container-lowest"),
        "应包含 Card 使用的 Tailwind 工具类"
    );
    assert!(css.contains(".rounded-full"), "应包含圆角工具类");

    // 带冒号的变体类在 CSS 中转义为 `\:`，不能按未转义字面量误判。
    assert!(
        css.contains(r".focus-visible\:outline-2"),
        "应包含 focus-visible 变体类（CSS 转义后）"
    );

    // 从 index.html 迁入的 daisyUI 主题变量应存在于共享产物。
    assert!(
        css.contains("[data-theme=one]"),
        "应包含 one 主题变量选择器"
    );
}
