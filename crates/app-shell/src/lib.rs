use dioxus::prelude::*;

pub use ui_components::RoleBadge;

const BASE_CSS: &str = r#"
/* Stitch - one (Dioxus) - Design System - dark-primary (contract CSS classes preserved) */
:root {
    color-scheme: dark;

    /* Fonts */
    --font-headline: "Outfit", sans-serif;
    --font-display: "Outfit", sans-serif;
    --font-title: "Geist", sans-serif;
    --font-body: "Geist", "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
    --font-label: "Geist", sans-serif;
    --font-code: "Geist Mono", "JetBrains Mono", "SFMono-Regular", Consolas, monospace;

    /* Light Material tokens */
    --light-primary: #95002A; --light-on-primary: #FFFFFF;
    --light-primary-container: #BE123C; --light-on-primary-container: #FFD0D2;
    --light-secondary: #006399; --light-on-secondary: #FFFFFF;
    --light-secondary-container: #7BC2FF; --light-on-secondary-container: #004F7B;
    --light-tertiary: #00524B; --light-on-tertiary: #FFFFFF;
    --light-tertiary-container: #006C63; --light-on-tertiary-container: #97EADE;
    --light-error: #BA1A1A; --light-on-error: #FFFFFF;
    --light-error-container: #FFDAD6; --light-on-error-container: #93000A;
    --light-background: #FFF8F7; --light-on-background: #271718;
    --light-surface: #FFF8F7; --light-surface-dim: #F0D3D4; --light-surface-bright: #FFF8F7;
    --light-surface-container-lowest: #FFFFFF; --light-surface-container-low: #FFF0F0;
    --light-surface-container: #FFE9E9; --light-surface-container-high: #FFE1E2;
    --light-surface-container-highest: #F9DCDC; --light-on-surface: #271718;
    --light-surface-variant: #FFDADB; --light-on-surface-variant: #5B4041;
    --light-outline: #8F6F70; --light-outline-variant: #E3BDBF;
    --light-inverse-surface: #3E2C2D; --light-inverse-on-surface: #FFEDEC; --light-inverse-primary: #FFB2B7;

    /* Dark Material tokens */
    --dark-primary: #FFB2B7; --dark-on-primary: #67001B;
    --dark-primary-container: #BE123C; --dark-on-primary-container: #FFD0D2;
    --dark-secondary: #94CCFF; --dark-on-secondary: #003352;
    --dark-secondary-container: #0168A0; --dark-on-secondary-container: #C9E3FF;
    --dark-tertiary: #82D5CA; --dark-on-tertiary: #003732;
    --dark-tertiary-container: #006C63; --dark-on-tertiary-container: #97EADE;
    --dark-error: #FFB4AB; --dark-on-error: #690005;
    --dark-error-container: #93000A; --dark-on-error-container: #FFDAD6;
    --dark-background: #1E0F10; --dark-on-background: #F9DCDC;
    --dark-surface: #1E0F10; --dark-surface-dim: #1E0F10; --dark-surface-bright: #473435;
    --dark-surface-container-lowest: #180A0B; --dark-surface-container-low: #271718;
    --dark-surface-container: #2B1B1C; --dark-surface-container-high: #372626;
    --dark-surface-container-highest: #423031; --dark-on-surface: #F9DCDC;
    --dark-surface-variant: #5B4041; --dark-on-surface-variant: #E3BDBF;
    --dark-outline: #AA888A; --dark-outline-variant: #5B4041;
    --dark-inverse-surface: #F9DCDC; --dark-inverse-on-surface: #3E2C2D; --dark-inverse-primary: #BB0F3A;

    /* Radii */
    --rounded-sm: 4px; --rounded-DEFAULT: 8px; --rounded-md: 12px; --rounded-lg: 16px; --rounded-full: 9999px;
    --rounded-box: 12px; --rounded-btn: 8px; --rounded-badge: 4px;

    /* Spacing */
    --gutter-xs: 4px; --gutter-sm: 8px; --gutter-md: 16px; --gutter-lg: 24px; --gutter-xl: 32px;
    --section: 48px; --page-margin: 24px;

    /* Motion */
    --state-change: 100ms; --surface-enter: 200ms; --surface-exit: 140ms;
    --ease-state-change: ease-out; --ease-surface-enter: cubic-bezier(0.2, 0, 0, 1); --ease-surface-exit: cubic-bezier(0.3, 0, 1, 1);

    /* Semantic aliases */
    --primary: var(--dark-primary); --on-primary: var(--dark-on-primary);
    --primary-container: var(--dark-primary-container); --on-primary-container: var(--dark-on-primary-container);
    --secondary: var(--dark-secondary); --on-secondary: var(--dark-on-secondary);
    --tertiary: var(--dark-tertiary); --on-tertiary: var(--dark-on-tertiary);
    --error: var(--dark-error); --on-error: var(--dark-on-error); --error-container: var(--dark-error-container);
    --background: var(--dark-background); --on-background: var(--dark-on-background);
    --surface: var(--dark-surface); --on-surface: var(--dark-on-surface);
    --surface-container-lowest: var(--dark-surface-container-lowest);
    --surface-container-low: var(--dark-surface-container-low);
    --surface-container: var(--dark-surface-container); --surface-container-high: var(--dark-surface-container-high);
    --surface-container-highest: var(--dark-surface-container-highest);
    --on-surface-variant: var(--dark-on-surface-variant); --outline: var(--dark-outline); --outline-variant: var(--dark-outline-variant);
    --inverse-surface: var(--dark-inverse-surface); --inverse-on-surface: var(--dark-inverse-on-surface); --inverse-primary: var(--dark-inverse-primary);
    --success: #15803D; --warning: #B45309;

    /* Legacy aliases */
    --card: var(--surface-container); --muted: var(--on-surface-variant); --muted-foreground: var(--on-surface-variant);
    --border: var(--outline-variant); --bg: var(--background); --fg: var(--on-surface);

    font-family: var(--font-body);
    background: var(--background);
    color: var(--on-surface);
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--background); color: var(--on-surface); font-family: var(--font-body); }
.app-shell { max-width: 1100px; margin: 0 auto; padding: 32px var(--page-margin) 64px; }
.app-header { display: flex; align-items: flex-end; justify-content: space-between; gap: var(--gutter-lg); margin-bottom: 22px; }
.app-brand h1 { margin: 0 0 6px; font-family: var(--font-headline); font-size: 30px; letter-spacing: -0.02em; }
.app-subtitle { margin: 0; color: var(--on-surface-variant); font-size: 14px; }
.app-nav { display: flex; gap: var(--gutter-sm); align-items: flex-end; }
.nav-link {
    border: none; background: transparent; color: var(--on-surface-variant);
    padding: 8px 0 12px; font-size: 14px; cursor: pointer;
    border-bottom: 2px solid transparent; text-decoration: none; border-radius: var(--rounded-sm);
}
.nav-link:hover { color: var(--on-surface); }
.nav-link.active { color: var(--on-surface); border-color: var(--primary); }
.notice {
    background: var(--dark-surface-container-high); border: 1px solid var(--warning); color: var(--dark-on-surface);
    border-radius: var(--rounded-md); padding: 14px 18px; margin-bottom: 22px; line-height: 1.6;
}
.notice-error { background: var(--dark-error-container); border: 1px solid var(--dark-error); color: var(--dark-on-error-container); }
.notice-warning { background: var(--dark-surface-container-high); border: 1px solid var(--warning); color: var(--dark-on-surface); }
.notice-detail { color: var(--on-surface-variant); font-size: 13px; }
.platform-label { color: var(--on-surface-variant); font-size: 13px; margin-top: 14px; }
.empty { color: var(--on-surface-variant); padding: 32px 0; text-align: center; }
.service-list { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: var(--gutter-md); }
.service-card {
    background: var(--surface-container); border: 1px solid var(--outline-variant);
    border-radius: var(--rounded-lg); padding: var(--gutter-lg); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25);
}
.card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--gutter-sm); }
.card-head h2 { margin: 0; font-size: 18px; line-height: 1.3; font-family: var(--font-headline); }
.description { color: var(--on-surface-variant); font-size: 14px; line-height: 1.6; min-height: 44px; }
.meta { display: grid; grid-template-columns: 1fr 1fr; gap: 12px 18px; margin: 18px 0 0; }
.meta div { display: flex; flex-direction: column; gap: 3px; }
.meta dt { color: var(--on-surface-variant); font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; }
.meta dd { margin: 0; font-size: 14px; }
.pager { display: flex; align-items: center; justify-content: center; gap: 16px; margin-top: 28px; color: var(--on-surface-variant); font-size: 13px; }
.stitch-pagination { flex-wrap: wrap; justify-content: space-between; }
.pagination-controls { display: inline-flex; align-items: center; justify-content: center; flex-wrap: wrap; gap: var(--gutter-xs); }
.pagination-summary { color: var(--on-surface-variant); }
.pagination-ellipsis { padding: 0 var(--gutter-xs); color: var(--on-surface-variant); }
.pager button {
    border: 1px solid var(--outline-variant); background: var(--surface-container); color: var(--on-surface);
    border-radius: var(--rounded-DEFAULT); padding: 8px 14px; font-size: 13px; cursor: pointer;
}
.pager button:hover:not(:disabled) { background: var(--surface-container-high); }
.pager button:disabled { opacity: 0.4; cursor: not-allowed; }
.mono { font-family: var(--font-code); font-size: 12px !important; color: var(--on-surface-variant); }
.badge {
    display: inline-flex; align-items: center; border-radius: var(--rounded-full);
    padding: 4px 10px; font-size: 12px; font-weight: 600; text-transform: uppercase;
    letter-spacing: 0.05em; white-space: nowrap; border: 1px solid transparent;
}
.badge-healthy { background: var(--dark-tertiary-container); color: #4ade80; border-color: #1d6b4a; }
.badge-degraded { background: var(--warning); color: #fff; border-color: #7a5a1d; }
.badge-down { background: var(--dark-error-container); color: var(--dark-error); border-color: #7f2633; }
.badge-unknown { background: var(--surface-container); color: var(--on-surface-variant); border-color: var(--outline-variant); }
.badge-open { background: var(--dark-secondary-container); color: var(--dark-secondary); border-color: var(--dark-secondary); }
.badge-in-progress, .badge-in_progress { background: var(--warning); color: #fff; border-color: #7a5a1d; }
.badge-resolved { background: var(--dark-tertiary-container); color: #4ade80; border-color: #1d6b4a; }
.badge-closed { background: var(--surface-container); color: var(--on-surface-variant); border-color: var(--outline-variant); }
.table-wrap { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; margin-top: 18px; }
th, td { text-align: left; padding: 10px 8px; vertical-align: top; }
th { color: var(--on-surface-variant); font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; border-bottom: 1px solid var(--outline-variant); }
td { border-bottom: 1px solid var(--outline-variant); font-size: 14px; }
td.payload { max-width: 320px; word-break: break-word; }
.card { background: var(--surface-container); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); padding: var(--gutter-lg); box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25); }
.card-head { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--gutter-sm); }
.card-head h2 { margin: 0; font-size: 18px; line-height: 1.3; font-family: var(--font-headline); }
.card-body { margin-top: 14px; color: var(--on-surface); font-size: 14px; line-height: 1.6; }
.spinner { display: inline-flex; align-items: center; gap: 10px; color: var(--on-surface-variant); font-size: 13px; padding: 12px 0; }
.spinner-dot { width: 14px; height: 14px; border-radius: 50%; border: 2px solid var(--outline-variant); border-top-color: var(--primary); animation: spin 0.9s linear infinite; }
.spinner-label { color: var(--on-surface-variant); }
@keyframes spin { to { transform: rotate(360deg); } }
.badge-role-viewer { background: var(--surface-container); color: var(--on-surface-variant); border: 1px solid var(--outline-variant); }
.badge-role-operator { background: var(--dark-secondary-container); color: var(--dark-secondary); border: 1px solid var(--dark-secondary); }
.badge-role-admin { background: var(--warning); color: #fff; border: 1px solid #7a5a1d; }
.login-shell { max-width: 420px; margin: 0 auto; padding: 48px var(--page-margin) 64px; }
.login-card { background: var(--surface-container); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); padding: 28px; box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25); }
.login-title { margin: 0 0 6px; font-family: var(--font-headline); font-size: 24px; letter-spacing: -0.02em; }
.login-subtitle { margin: 0 0 22px; color: var(--on-surface-variant); font-size: 14px; line-height: 1.6; }
.login-form { display: grid; gap: 14px; }
.login-actions { display: flex; align-items: center; gap: var(--gutter-sm); margin-top: 6px; }
.login-error { color: var(--dark-error); font-size: 13px; }
.user-row { display: flex; align-items: center; gap: 10px; font-size: 13px; color: var(--on-surface-variant); }
.user-row .user-name { color: var(--on-surface); font-weight: 600; }
.user-row button { border: 1px solid var(--outline-variant); background: var(--surface-container); color: var(--on-surface); border-radius: var(--rounded-DEFAULT); padding: 6px 12px; font-size: 12px; cursor: pointer; }
.user-row button:hover { background: var(--surface-container-high); }
.field { display: grid; gap: 6px; }
.field-label { color: var(--on-surface-variant); font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; }
.field-input { background: var(--surface-container); border: 1px solid var(--outline-variant); border-radius: var(--rounded-DEFAULT); color: var(--on-surface); padding: 10px 12px; font-size: 14px; font-family: inherit; min-width: 0; }
.field-input:focus { outline: 2px solid var(--primary); outline-offset: 1px; }
.notice-info { background: var(--dark-secondary-container); border: 1px solid var(--dark-secondary); color: var(--dark-secondary); }
.notice-message { font-weight: 600; }

/* scaffold + workbench layouts */
.scaffold-shell { display: grid; grid-template-columns: 220px minmax(0, 1fr) 360px; gap: 0; min-height: 100vh; }
.scaffold-side { border-right: 1px solid var(--outline-variant); padding: 16px; background: var(--surface-container-low); display: flex; flex-direction: column; gap: 12px; min-width: 0; }
.scaffold-main { padding: 24px; display: flex; flex-direction: column; gap: 16px; min-width: 0; }
.scaffold-header { display: flex; justify-content: space-between; gap: 16px; align-items: flex-start; flex-wrap: wrap; }
.scaffold-header h1 { margin: 0; font-family: var(--font-headline); font-size: 24px; }
.scaffold-header p { margin: 4px 0 0; color: var(--on-surface-variant); font-size: 14px; max-width: 50ch; }
.scaffold-card { display: flex; flex-direction: column; gap: 18px; }
.scaffold-section { display: flex; flex-direction: column; gap: 8px; }
.choice-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
.choice { border: 1px solid var(--outline-variant); background: transparent; color: var(--on-surface-variant); border-radius: var(--rounded-btn); padding: 10px; cursor: pointer; font-family: inherit; }
.choice.active { border-color: var(--primary); background: var(--surface-container-low); color: var(--primary); }
.kit-header, .wb-top, .order-header { display: flex; justify-content: space-between; align-items: center; }
.kit-header { gap: 12px; flex-wrap: wrap; }
.kit-presets { display: flex; gap: 6px; }
.kit-btn { border: 1px solid var(--outline-variant); background: transparent; color: var(--on-surface-variant); border-radius: var(--rounded-sm); padding: 4px 8px; font-size: 11px; cursor: pointer; }
.kit-btn.active { background: var(--primary); color: var(--on-primary); border-color: var(--primary); }
.prim-grid { display: flex; flex-wrap: wrap; gap: 6px; }
.chip { border: 1px solid var(--outline-variant); color: var(--on-surface-variant); font-family: var(--font-code); font-size: 11px; padding: 3px 8px; border-radius: var(--rounded-sm); text-transform: none; }
.chip.active { border-color: var(--primary); color: var(--primary); }
.scaffold-actions { display: flex; justify-content: space-between; align-items: center; gap: 12px; border-top: 1px solid var(--outline-variant); padding-top: 14px; flex-wrap: wrap; }
.scaffold-term { border-left: 1px solid var(--outline-variant); padding: 16px; background: var(--surface-container-low); display: flex; flex-direction: column; gap: 12px; min-width: 0; }
.command-bar { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: 10px 12px; overflow-x: auto; background: var(--surface-container-lowest); font-size: 12px; }
.terminal { background: var(--inverse-surface); color: var(--inverse-on-surface); border-radius: var(--rounded-md); padding: 12px; font-family: var(--font-code); font-size: 12px; overflow-x: auto; display: flex; flex-direction: column; gap: 4px; margin: 0; }
.menu-sm { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
.menu-item { display: flex; justify-content: space-between; gap: 8px; padding: 8px; border-radius: var(--rounded-sm); color: var(--on-surface-variant); }
.menu-item.active { background: var(--surface-container-lowest); border: 1px solid var(--outline-variant); color: var(--primary); }
.steps { list-style: none; display: flex; gap: 12px; padding: 0; margin: 0; font-size: 12px; color: var(--on-surface-variant); }
.step.active { color: var(--primary); }
button.btn-primary { border: none; background: var(--primary); color: var(--on-primary); border-radius: var(--rounded-btn); padding: 10px 14px; font-weight: 600; cursor: pointer; }
.wb-root { min-height: 100vh; display: flex; flex-direction: column; background: var(--background); max-width: 100%; }
.wb-top { position: sticky; top: 0; z-index: 5; gap: 16px; padding: 12px 24px; min-height: 64px; border-bottom: 1px solid var(--outline-variant); background: var(--surface-container-lowest); }
.wb-brand { display: flex; align-items: center; gap: 8px; font-family: var(--font-headline); font-size: 18px; }
.wb-logo { font-weight: 700; }
.wb-nav { display: flex; gap: 4px; }
.wb-link { color: var(--on-surface-variant); text-decoration: none; padding: 8px 12px; border-radius: var(--rounded-btn); font-size: 14px; }
.wb-link.active { background: var(--surface-container-low); color: var(--primary); border: 1px solid var(--outline-variant); }
.wb-actions { display: flex; align-items: center; gap: 8px; }
.wb-grid { flex: 1; display: grid; grid-template-columns: 240px 1fr 380px; min-width: 0; }
.wb-grid > * { min-width: 0; max-width: 100%; }
.wb-left, .wb-right { padding: 16px; display: flex; flex-direction: column; gap: 12px; background: var(--surface-container-low); min-width: 0; }
.wb-left { border-right: 1px solid var(--outline-variant); }
.wb-right { border-left: 1px solid var(--outline-variant); }
.wb-center { padding: 24px; display: flex; flex-direction: column; gap: 16px; }
.wb-center-head { display: flex; justify-content: space-between; gap: 16px; align-items: flex-start; flex-wrap: wrap; }
.wb-center-head h1 { margin: 0 0 4px; font-family: var(--font-headline); font-size: 24px; }
.wb-center-head p { margin: 0; color: var(--on-surface-variant); font-size: 14px; max-width: 55ch; }
.wb-preview { display: flex; flex-direction: column; gap: 14px; }
.wb-preview-head { display: flex; justify-content: space-between; gap: 8px; align-items: center; border-bottom: 1px solid var(--outline-variant); padding-bottom: 10px; flex-wrap: wrap; }
.wb-preview-body { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; align-items: center; }
.wb-preview-body h2 { margin: 0 0 6px; font-family: var(--font-headline); font-size: 18px; }
.wb-preview-body p { margin: 0; color: var(--on-surface-variant); font-size: 14px; }
.signal-box { display: flex; justify-content: space-between; align-items: center; gap: 12px; background: var(--surface-container-low); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: 12px; }
.kpi-value { font-family: var(--font-headline); font-size: 22px; font-variant-numeric: tabular-nums; }
.cmd-bar { display: flex; justify-content: space-between; align-items: center; gap: 8px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: 10px 12px; background: var(--surface-container-lowest); }
.tpl-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
.tpl { display: flex; flex-direction: column; gap: 8px; }
.tpl h3 { margin: 0; font-family: var(--font-headline); }
.tpl p { margin: 0; color: var(--on-surface-variant); font-size: 13px; flex: 1; }
.seg { display: inline-flex; border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); padding: 4px; gap: 4px; background: var(--surface-container-low); }
.seg button { border: none; background: transparent; color: var(--on-surface-variant); border-radius: var(--rounded-sm); padding: 6px 10px; cursor: pointer; }
.seg button.active { background: var(--surface-container-lowest); color: var(--primary); }
.seg.small { align-self: flex-start; }
.code-block { background: var(--inverse-surface); color: var(--inverse-on-surface); border-radius: var(--rounded-md); padding: 12px; font-family: var(--font-code); font-size: 12px; overflow-x: auto; display: flex; flex-direction: column; gap: 4px; margin: 0; min-width: 0; max-width: 100%; }
.code-block code { white-space: pre-wrap; overflow-wrap: anywhere; min-width: 0; }
.menu-item { width: 100%; display: flex; justify-content: space-between; align-items: center; gap: 8px; border: 1px solid transparent; background: transparent; color: var(--on-surface); padding: 8px; border-radius: var(--rounded-sm); cursor: pointer; }

/* Reuse Stitch `one (Dioxus)` component styling for baseline `stitch_primitives`. */
.stitch-card { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); padding: var(--gutter-lg); }

.stitch-dropdown, .stitch-dropdown-menu-root, .stitch-context-menu { position: relative; display: inline-flex; flex-direction: column; }
.stitch-dropdown-trigger { display: inline-flex; align-items: center; justify-content: center; gap: var(--gutter-sm); padding: var(--gutter-sm) var(--gutter-md); border-radius: var(--rounded-DEFAULT); border: 1px solid var(--outline-variant); background: var(--surface-container-lowest); color: var(--on-surface); cursor: pointer; }
.stitch-dropdown-trigger:hover { background: var(--surface-container-low); }
.stitch-dropdown-menu { list-style: none; margin: var(--gutter-xs) 0 0; padding: var(--gutter-xs); min-width: 12rem; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); color: var(--on-surface); box-shadow: 0 10px 24px rgba(0, 0, 0, 0.18); z-index: 20; }
.stitch-dropdown-menu li { margin: 0; padding: 8px 10px; border-radius: var(--rounded-sm); }
.stitch-dropdown-menu li[role="menuitem"]:hover { background: var(--surface-container-low); color: var(--primary); }
.stitch-dropdown-menu .menu-item { color: var(--on-surface); }
.stitch-dropdown-menu .menu-item:hover { background: var(--surface-container-low); color: var(--primary); }

.stitch-badge { border-color: var(--outline-variant); color: var(--on-surface-variant); background: var(--surface-container-low); }
.stitch-avatar { display: inline-flex; align-items: center; justify-content: center; width: 32px; height: 32px; border-radius: var(--rounded-full); border: 1px solid var(--outline-variant); background: var(--surface-container); color: var(--on-surface); font-size: 12px; font-weight: 600; }

.slider-header { display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-sm); }
.slider-value { color: var(--primary); font-family: var(--font-code); font-size: 12px; font-variant-numeric: tabular-nums; }
.slider-input { width: 100%; accent-color: var(--primary); }
.slider-input:disabled { cursor: not-allowed; opacity: 0.6; }

.input-field-control { position: relative; display: flex; align-items: center; min-width: 0; }
.input-field-control .field-input { width: 100%; min-width: 0; }
.input-field-control .input-field-icon { position: absolute; left: 10px; color: var(--on-surface-variant); pointer-events: none; }
.input-field-control:has(.input-field-icon) .field-input { padding-left: 34px; }
.form-field-message { margin: 0; font-size: 12px; }
.textarea-header { display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-sm); }
.textarea-counter { flex-shrink: 0; color: var(--on-surface-variant); font-size: 11px; font-variant-numeric: tabular-nums; }
.field-error { margin: 0; font-size: 12px; color: var(--error); }
.field-description { margin: 0; font-size: 12px; color: var(--on-surface-variant); }
.form-field-error .field-input { border-color: var(--error); }
.form-field-error .field-input:focus-visible { outline-color: var(--error); }
.form-field-disabled { opacity: 0.65; }
.field .stitch-checkbox, .field .stitch-radio { align-self: flex-start; }
.stitch-checkbox, .stitch-radio { display: inline-flex; align-items: center; gap: var(--gutter-sm); color: var(--on-surface); cursor: pointer; }
.stitch-checkbox input, .stitch-radio input { accent-color: var(--primary); }
.stitch-toggle { display: inline-flex; align-items: center; justify-content: space-between; gap: var(--gutter-sm); color: var(--on-surface); cursor: pointer; }
.stitch-toggle input { accent-color: var(--primary); }
.stitch-checkbox input:focus-visible, .stitch-radio input:focus-visible, .stitch-toggle input:focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }

.stitch-table { width: 100%; border-collapse: collapse; border-spacing: 0; color: var(--on-surface); background: var(--surface-container-lowest); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; }
.stitch-table-select-cell { width: 40px; padding: var(--gutter-sm) var(--gutter-md); border-bottom: 1px solid var(--outline-variant); }
.stitch-table-select-cell input { accent-color: var(--primary); }
.stitch-table-sort { display: inline-flex; align-items: center; gap: var(--gutter-xs); border: none; background: transparent; color: inherit; cursor: pointer; font: inherit; letter-spacing: inherit; padding: 0; text-transform: inherit; }
.stitch-table-sort .material-symbols-outlined { font-size: 16px; }
/* 内联 SVG 图标尺寸：与旧字体版等价（1em 方框随字号缩放），三端共用。 */
.material-symbols-outlined { width: 1em; height: 1em; vertical-align: middle; flex-shrink: 0; }
.stitch-table-sort.active { color: var(--primary); }
.stitch-table-row-selected { background: var(--surface-container-low); }
.stitch-table caption { text-align: left; padding: var(--gutter-sm) var(--gutter-md); color: var(--on-surface-variant); background: var(--surface-container-low); border-bottom: 1px solid var(--outline-variant); }
.stitch-table th { text-align: left; padding: var(--gutter-sm) var(--gutter-md); border-bottom: 1px solid var(--outline-variant); color: var(--on-surface-variant); background: var(--surface-container-low); font-size: 11px; letter-spacing: 0.04em; }
.stitch-table td { padding: var(--gutter-sm) var(--gutter-md); border-bottom: 1px solid var(--outline-variant); font-size: 14px; }
.stitch-table tr:last-child td { border-bottom: none; }

.stitch-accordion { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); overflow: hidden; }
.stitch-accordion-trigger { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-md); padding: var(--gutter-sm) var(--gutter-md); border: none; background: transparent; color: var(--on-surface); cursor: pointer; }
.stitch-accordion-trigger:disabled { cursor: not-allowed; opacity: 0.6; }
.stitch-accordion-icon { color: var(--on-surface-variant); }
.stitch-accordion-body { padding: 0 var(--gutter-md) var(--gutter-md); border-top: 1px solid var(--outline-variant); color: var(--on-surface-variant); }
.stitch-tabs { display: flex; align-items: center; gap: var(--gutter-xs); flex-wrap: wrap; border-bottom: 1px solid var(--outline-variant); }
.stitch-tabs:has(.stitch-tablist) { display: block; border-bottom: none; }
.stitch-tablist { display: inline-flex; align-items: center; gap: var(--gutter-xs); flex-wrap: wrap; padding: var(--gutter-xs); border: 1px solid var(--outline-variant); border-radius: var(--rounded-DEFAULT); background: var(--surface-container-low); }
.stitch-tabs .tab { border: none; border-bottom: 2px solid transparent; background: transparent; color: var(--on-surface-variant); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.stitch-tabs .tab.tab-active { color: var(--primary); border-bottom-color: var(--primary); }
.stitch-tablist .tab { border: 1px solid transparent; border-radius: var(--rounded-sm); }
.stitch-tablist .tab.tab-active { background: var(--surface-container-lowest); border-color: var(--outline-variant); border-bottom-color: var(--outline-variant); }
.stitch-tab-with-icon { display: inline-flex; align-items: center; gap: var(--gutter-xs); }
.stitch-tab-panel { margin-top: var(--gutter-md); padding: var(--gutter-md); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); }
.stitch-tab-panel p { margin: 0; }

.stitch-drawer { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.stitch-drawer > button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-DEFAULT); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.stitch-drawer-panel { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container); padding: var(--gutter-md); }
.stitch-modal-wrap { display: inline-flex; flex-direction: column; gap: var(--gutter-sm); }
.stitch-modal-wrap > button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-DEFAULT); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.stitch-modal { border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); background: var(--surface-container); padding: var(--gutter-lg); max-width: min(560px, 100%); }
.stitch-modal h3 { margin-top: 0; font-family: var(--font-headline); }

.stitch-tooltip { position: relative; display: inline-flex; }
.stitch-tooltip-tip { display: none; position: absolute; bottom: calc(100% + 6px); left: 50%; transform: translateX(-50%); white-space: nowrap; border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: var(--inverse-surface); color: var(--inverse-on-surface); padding: 4px 8px; font-size: 12px; z-index: 30; }
.stitch-tooltip:hover .stitch-tooltip-tip, .stitch-tooltip:focus-within .stitch-tooltip-tip { display: block; }
.stitch-toast { display: flex; align-items: flex-start; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container); padding: var(--gutter-md); color: var(--on-surface); box-shadow: 0 10px 24px rgba(0, 0, 0, 0.18); }
.toast-body { flex: 1; min-width: 0; }
.toast-body p { margin: 4px 0 0; }
.toast-actions { display: flex; gap: var(--gutter-xs); }
.stitch-alert { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-low); padding: var(--gutter-md); color: var(--on-surface); }
.stitch-loading { display: inline-flex; align-items: center; color: var(--on-surface-variant); font-size: 13px; }
.stitch-skeleton { min-height: 48px; border-radius: var(--rounded-md); background: var(--surface-container); animation: spin 0.9s linear infinite; }
.stitch-skeleton { animation: none; opacity: 0.65; }
.stitch-breadcrumb { display: flex; align-items: center; flex-wrap: wrap; gap: var(--gutter-xs); color: var(--on-surface-variant); font-size: 13px; }
.stitch-breadcrumb span { color: inherit; }

.stitch-code-block { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; background: var(--surface-container-lowest); }
.stitch-code-head { display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-sm); padding: var(--gutter-sm) var(--gutter-md); border-bottom: 1px solid var(--outline-variant); background: var(--surface-container-low); }
.stitch-file-upload { gap: var(--gutter-xs); }
.stitch-file-upload input { max-width: 100%; }
.stitch-file-upload-dropzone { width: 100%; max-width: 32rem; }
.stitch-file-upload-dropzone .file-upload-input { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0; }
.stitch-file-upload-dropzone .file-upload-dropzone-body { width: 100%; padding: var(--gutter-lg); border: 1px dashed var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-low); color: var(--on-surface); cursor: pointer; display: flex; flex-direction: column; align-items: center; text-align: center; gap: var(--gutter-xs); transition: background 0.15s, border-color 0.15s; }
.stitch-file-upload-dropzone .file-upload-dropzone-body:hover { background: var(--surface-container-lowest); border-color: var(--outline); }
.stitch-file-upload-dropzone.form-field-disabled .file-upload-dropzone-body { cursor: not-allowed; opacity: 0.65; }
.stitch-file-upload-dropzone.form-field-error .file-upload-dropzone-body { border-color: var(--error); }
.stitch-file-upload-dropzone .file-upload-dropzone-icon { color: var(--primary); font-size: 28px; }
.stitch-file-upload-dropzone .file-upload-dropzone-prompt { font-weight: 600; }
.stitch-file-upload-dropzone .file-upload-dropzone-hint { color: var(--on-surface-variant); font-size: 12px; }
.stitch-server-action { display: inline-flex; align-items: center; gap: var(--gutter-sm); flex-wrap: wrap; }
.menu-item.active { background: var(--surface-container-lowest); border-color: var(--outline-variant); color: var(--primary); }
.wb-targets { display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--outline-variant); padding-top: 12px; }
.mini { padding: 10px; display: flex; flex-direction: column; gap: 4px; }
.mini h3 { margin: 0 0 4px; font-size: 14px; }
.mini p { margin: 0; font-size: 12px; color: var(--on-surface-variant); }
button.btn-outline { border: 1px solid var(--outline-variant); background: transparent; color: var(--on-surface); border-radius: var(--rounded-btn); padding: 8px 12px; cursor: pointer; }
button.btn-ghost { border: none; background: transparent; color: var(--on-surface-variant); cursor: pointer; padding: 8px; }
button.btn-icon { width: 36px; height: 36px; display: inline-flex; align-items: center; justify-content: center; padding: 0; }
button.btn-primary:disabled, button.btn-outline:disabled { opacity: 0.6; cursor: not-allowed; }

/* Theme presets + light/dark + responsive tablet */
[data-theme="one"], [data-theme="one-ocean"], [data-theme="one-forest"] {
    color-scheme: light;
    --background: var(--light-background); --on-background: var(--light-on-background);
    --surface: var(--light-surface); --on-surface: var(--light-on-surface);
    --surface-container-lowest: var(--light-surface-container-lowest);
    --surface-container-low: var(--light-surface-container-low);
    --surface-container: var(--light-surface-container);
    --surface-container-high: var(--light-surface-container-high);
    --surface-container-highest: var(--light-surface-container-highest);
    --on-surface-variant: var(--light-on-surface-variant); --outline: var(--light-outline); --outline-variant: var(--light-outline-variant);
    --inverse-surface: var(--light-inverse-surface); --inverse-on-surface: var(--light-inverse-on-surface); --inverse-primary: var(--light-inverse-primary);
}
[data-theme="one"], [data-theme="one-dark"] { --primary: var(--light-primary); }
[data-theme="one"], [data-theme="one-dark"] { --on-primary: var(--light-on-primary); }
[data-theme="one"] { --primary: var(--light-primary); --on-primary: var(--light-on-primary); --secondary: var(--light-secondary); --on-secondary: var(--light-on-secondary); --tertiary: var(--light-tertiary); }
[data-theme="one-dark"], [data-theme="one-ocean-dark"], [data-theme="one-forest-dark"] {
    color-scheme: dark;
    --background: var(--dark-background); --on-background: var(--dark-on-background);
    --surface: var(--dark-surface); --on-surface: var(--dark-on-surface);
    --surface-container-lowest: var(--dark-surface-container-lowest);
    --surface-container-low: var(--dark-surface-container-low);
    --surface-container: var(--dark-surface-container);
    --surface-container-high: var(--dark-surface-container-high);
    --surface-container-highest: var(--dark-surface-container-highest);
    --on-surface-variant: var(--dark-on-surface-variant); --outline: var(--dark-outline); --outline-variant: var(--dark-outline-variant);
    --inverse-surface: var(--dark-inverse-surface); --inverse-on-surface: var(--dark-inverse-on-surface); --inverse-primary: var(--dark-inverse-primary);
}
[data-theme="one-dark"] { --primary: var(--dark-primary); --on-primary: var(--dark-on-primary); --secondary: var(--dark-secondary); --on-secondary: var(--dark-on-secondary); --tertiary: var(--dark-tertiary); }
[data-theme="one-ocean"], [data-theme="one-ocean-dark"] { --primary: #006399; --on-primary: #FFFFFF; --secondary: #00524B; --tertiary: #15803D; }
[data-theme="one-ocean-dark"] { --primary: #94CCFF; --on-primary: #003352; --secondary: #82D5CA; --tertiary: #15803D; }
[data-theme="one-forest"], [data-theme="one-forest-dark"] { --primary: #00524B; --on-primary: #FFFFFF; --secondary: #006399; --tertiary: #B45309; }
[data-theme="one-forest-dark"] { --primary: #82D5CA; --on-primary: #003732; --secondary: #94CCFF; --tertiary: #B45309; }

/* Shared web subnav */
.web-page-stack { display: flex; flex-direction: column; gap: 16px; padding: 24px; }
.web-subnav { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; padding: 8px 0; border-bottom: 1px solid var(--outline-variant); }
.web-subnav .web-portal-nav-link { font-size: 13px; }

/* Web portal + component docs + playground (Stitch Dioxus Fullstack Suite · responsive) */
.web-portal { display: flex; flex-direction: column; gap: 32px; padding: 24px; background: var(--background); }
.web-portal-hero { display: flex; flex-direction: column; gap: 24px; }
.web-portal-nav { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; border-bottom: 1px solid var(--outline-variant); padding-bottom: 16px; }
.web-portal-nav a { color: var(--on-surface-variant); text-decoration: none; font-size: 14px; }
.web-portal-nav a:hover { color: var(--primary); }
.web-portal-nav-links { display: flex; align-items: center; gap: 4px; flex-wrap: wrap; }
.web-portal-nav-link { padding: 8px 10px; border-radius: var(--rounded-btn); }
.web-portal-nav-link.active { background: var(--surface-container-low); color: var(--primary); border: 1px solid var(--outline-variant); }
.web-portal-nav-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.web-portal-hero-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 24px; align-items: center; min-width: 0; }
.web-portal-hero-grid > * { min-width: 0; max-width: 100%; }
.web-portal-copy { display: flex; flex-direction: column; gap: 16px; min-width: 0; max-width: 100%; }
.web-portal-copy h1 { margin: 0; font-family: var(--font-headline); font-size: 36px; line-height: 1.15; }
.web-portal-copy p { margin: 0; color: var(--on-surface-variant); max-width: 60ch; }
.web-portal-meta { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.web-portal-actions { display: flex; gap: 10px; flex-wrap: wrap; }
.web-portal-install { align-items: center; gap: 10px; }
.web-portal-install code { flex: 1; min-width: 0; overflow-x: auto; white-space: nowrap; }
.web-portal-stats { display: flex; gap: 8px; flex-wrap: wrap; }
.web-portal-terminal { min-height: 220px; }
.web-portal-sandbox { display: flex; flex-direction: column; gap: 14px; min-width: 0; max-width: 100%; }
.web-portal-sandbox-body { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; align-items: start; }
.web-portal-sandbox-code, .web-portal-sandbox-preview { display: flex; flex-direction: column; gap: 10px; }
.web-portal-section { display: flex; flex-direction: column; gap: 16px; }
.web-portal-section h2 { margin: 0; font-family: var(--font-headline); }
.web-portal-cards button.btn-ghost { align-self: flex-start; }
.web-portal-flow { display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; }
.component-docs-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; }
.component-docs-grid h2 { margin: 8px 0 0; font-size: 18px; }
.component-docs-inspector h3 { margin: 12px 0 6px; }
.component-docs-inspector .menu-item { padding: 6px 8px; }
.playground-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(240px, 100%), 1fr)); gap: 12px; }
.primitive-demo { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
.primitive-demo h2 { margin: 0; font-family: var(--font-code); font-size: 14px; color: var(--on-surface-variant); }

/* Templates library (Stitch one 全栈模板 · responsive desktop + mobile) */
.templates-card-foot { justify-content: space-between; gap: 8px; flex-wrap: wrap; margin-top: auto; }
.tpl h2 { margin: 0; font-family: var(--font-headline); font-size: 18px; }
.tpl-card { gap: 10px; cursor: pointer; }
.tpl-card.active { border-color: var(--primary); box-shadow: inset 0 0 0 1px var(--primary); }
.tpl-card .kpi-head { display: flex; justify-content: space-between; gap: 8px; align-items: center; flex-wrap: wrap; }
.templates-inspector h2 { margin: 0; font-family: var(--font-headline); font-size: 18px; }
.templates-tree { white-space: normal; }
.templates-notes { display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--outline-variant); padding-top: 12px; }
.templates-notes h3 { margin: 0; font-size: 14px; }
.templates-filters { flex-direction: column; align-items: stretch; }
.templates-filters .kit-btn { justify-content: space-between; display: flex; gap: 8px; align-items: center; width: 100%; }

/* Diagnostics */
.build-diagnostics { display: flex; flex-direction: column; gap: 20px; padding: 24px; }
.diag-header { display: flex; justify-content: space-between; gap: 16px; align-items: flex-start; flex-wrap: wrap; }
.diag-header h1 { margin: 0 0 6px; font-family: var(--font-headline); font-size: 28px; }
.diag-header p { margin: 0; color: var(--on-surface-variant); max-width: 60ch; }
.kpi-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; }
.kpi { display: flex; flex-direction: column; gap: 6px; }
.kpi-note { margin: 0; color: var(--on-surface-variant); font-size: 12px; }
.kpi-head { display: flex; justify-content: space-between; gap: 8px; align-items: flex-start; }
.diag-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; min-width: 0; }
.diag-grid > * { min-width: 0; max-width: 100%; }
.diag-grid h2 { margin: 0 0 10px; font-family: var(--font-headline); font-size: 18px; }
.diag-status { margin: 0; color: var(--on-surface-variant); font-size: 13px; }

/* Order & sync */
.order-sync { display: flex; flex-direction: column; gap: 16px; padding: 24px; }
.order-header { gap: 12px; flex-wrap: wrap; }
.order-header-actions { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
.order-kpis { display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; }
.order-split { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr); gap: 16px; align-items: start; min-width: 0; }
.order-split > * { min-width: 0; max-width: 100%; }
.order-pane { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
.order-list, .order-inspector { max-width: 100%; }
.order-pane-head { display: flex; justify-content: space-between; gap: 12px; align-items: flex-start; flex-wrap: wrap; }
.order-pane-head h1, .order-pane-head h2 { margin: 0; font-family: var(--font-headline); }
.order-pane-head p { margin: 4px 0 0; }
.order-table-wrap { overflow-x: auto; min-width: 0; max-width: 100%; }
.sc-row { cursor: pointer; }
.sc-row.active td { background: var(--surface-container-low); color: var(--primary); }
.order-steps { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
.order-steps li { padding-left: 18px; position: relative; color: var(--on-surface-variant); font-size: 13px; }
.order-steps li::before { content: "○"; position: absolute; left: 0; color: var(--outline); }
.order-steps li.done { color: var(--on-surface); }
.order-steps li.done::before { content: "●"; color: var(--primary); }
.order-metadata { display: flex; flex-direction: column; gap: 8px; }
.order-metadata p { margin: 0; display: flex; justify-content: space-between; gap: 12px; font-size: 13px; }
.order-metadata p span:first-child { color: var(--on-surface-variant); }
.order-tag-input { display: flex; flex-direction: column; gap: 8px; }
.order-tag-input input { background: var(--surface-container); border: 1px solid var(--outline-variant); border-radius: var(--rounded-DEFAULT); color: var(--on-surface); padding: 10px 12px; font-size: 14px; font-family: inherit; }
.order-actions { display: flex; justify-content: space-between; gap: 12px; align-items: center; flex-wrap: wrap; margin-top: auto; }

/* Playground shell tweak */
.playground-shell { min-height: auto; }
.empty-state { display: flex; flex-direction: column; gap: 8px; padding: 24px; }
.empty-state h2 { margin: 0; font-family: var(--font-headline); font-size: 20px; }

/* Display + layout extensions */
.stitch-address-picker { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.address-picker-regions { display: flex; gap: var(--gutter-xs); flex-wrap: wrap; }
.address-picker-regions button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.stitch-cascade-select { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gutter-sm); }
.stitch-cropper { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; }
.cropper-preview { position: relative; max-width: 100%; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; aspect-ratio: 1; }
.cropper-preview img { display: block; width: 100%; height: 100%; object-fit: cover; }
.cropper-selection { position: absolute; border: 2px solid var(--primary); box-shadow: 0 0 0 9999px rgba(0,0,0,0.35); pointer-events: none; }
.cropper-controls { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--gutter-xs); }
.cropper-controls label { display: flex; flex-direction: column; gap: 2px; font-size: 11px; }
.stitch-infinite-scroll { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.infinite-scroll-list { max-height: 240px; overflow: auto; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm); }
.stitch-mention { position: relative; }
.stitch-mention .stitch-dropdown-menu { position: absolute; top: calc(100% + 4px); left: 0; right: 0; z-index: 30; }
.stitch-rich-text-editor { display: flex; flex-direction: column; gap: var(--gutter-xs); }
.rich-text-toolbar { display: flex; gap: var(--gutter-xs); flex-wrap: wrap; }
.rich-text-toolbar button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.rich-text-area { min-height: 120px; }
.stitch-signature { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.signature-canvas { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); max-width: 100%; touch-action: none; }
.stitch-tour { position: fixed; z-index: 50; right: var(--gutter-lg); bottom: var(--gutter-lg); max-width: min(360px, calc(100vw - 32px)); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); background: var(--surface-container); padding: var(--gutter-md); box-shadow: 0 12px 32px rgba(0,0,0,0.24); display: flex; flex-direction: column; gap: var(--gutter-sm); }
.tour-message { margin: 0; }
.tour-actions { display: flex; justify-content: flex-end; gap: var(--gutter-xs); }
.stitch-virtual-list { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: auto; }
.virtual-list-item { display: flex; align-items: center; padding: 0 var(--gutter-sm); border-bottom: 1px solid var(--outline-variant); }
.stitch-qr-code { display: inline-flex; flex-direction: column; align-items: center; gap: var(--gutter-xs); max-width: 100%; }
.qr-code-svg svg { width: 160px; height: 160px; max-width: 100%; }
.stitch-credit-card-input { gap: var(--gutter-xs); }
.credit-card-input-wrap { display: flex; align-items: center; gap: var(--gutter-xs); }
.credit-card-input-wrap input { flex: 1; min-width: 0; }
.stitch-cron-picker { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.cron-presets { display: flex; gap: 4px; flex-wrap: wrap; }
.cron-presets button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: var(--surface-container-low); color: var(--on-surface-variant); padding: 4px 8px; font-family: var(--font-code); font-size: 11px; cursor: pointer; }
.cron-presets button.active { color: var(--primary); border-color: var(--primary); }
.stitch-env-editor { display: flex; flex-direction: column; gap: var(--gutter-xs); }
.env-editor-row { display: grid; grid-template-columns: 1fr 1fr auto; gap: var(--gutter-xs); min-width: 0; }
.stitch-json-viewer { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; min-width: 0; }
.json-viewer-pre { border-radius: 0; }
.stitch-markdown-preview { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; }
.stitch-markdown-preview p { margin: 0; }
.stitch-permission-matrix { overflow-x: auto; min-width: 0; }
.permission-matrix-table { width: 100%; border-collapse: collapse; }
.permission-matrix-table th, .permission-matrix-table td { border: 1px solid var(--outline-variant); padding: var(--gutter-xs); text-align: center; }
.permission-matrix-table td:first-child { text-align: left; }
.stitch-pull-to-refresh { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; }
.pull-refresh-button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-sm); cursor: pointer; }
.stitch-swipe-action { display: flex; flex-direction: column; gap: var(--gutter-xs); min-width: 0; }
.swipe-action-content { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container); color: var(--on-surface); padding: var(--gutter-md); cursor: pointer; text-align: left; }
.swipe-action-actions { display: flex; gap: var(--gutter-xs); flex-wrap: wrap; }
.swipe-action-actions button { border: none; border-radius: var(--rounded-btn); background: var(--primary); color: var(--on-primary); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.stitch-color-picker { gap: var(--gutter-xs); }
.color-picker-input { width: 48px; height: 32px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: transparent; padding: 0; }
.stitch-audio-player, .stitch-video-player { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; max-width: 100%; }
.stitch-audio-player audio, .stitch-video-player video { width: 100%; max-width: 100%; }
.stitch-masonry { min-width: 0; column-gap: var(--gutter-sm); }
.masonry-item { break-inside: avoid; margin: 0 0 var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-md); background: var(--surface-container-lowest); white-space: pre-wrap; }
.stitch-kanban { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; }
.kanban-board { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--gutter-sm); }
.kanban-column { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-low); padding: var(--gutter-sm); min-width: 0; }
.kanban-column h4 { margin-bottom: var(--gutter-sm); }
.kanban-cards { display: flex; flex-direction: column; gap: var(--gutter-xs); }
.kanban-card { border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: var(--surface-container-lowest); padding: var(--gutter-sm); }
.stitch-tree-view ul { list-style: none; margin: 0; padding-left: var(--gutter-md); }
.stitch-tree-view > ul { padding-left: 0; }
.tree-node { border: none; background: transparent; color: var(--on-surface); padding: var(--gutter-xs); border-radius: var(--rounded-sm); cursor: pointer; }
.tree-node.active { background: var(--surface-container-low); color: var(--primary); }
.stitch-heatmap { display: grid; gap: 2px; min-width: 0; }
.heatmap-cell { min-height: 18px; border-radius: 2px; background: var(--surface-container); }
.heatmap-level-0 { background: var(--surface-container); }
.heatmap-level-1 { background: var(--primary-container); opacity: 0.45; }
.heatmap-level-2 { background: var(--primary-container); opacity: 0.65; }
.heatmap-level-3 { background: var(--primary); opacity: 0.8; }
.heatmap-level-4 { background: var(--primary); }
.stitch-transfer { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gutter-md); min-width: 0; }
.transfer-pane { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm); min-width: 0; }
.transfer-pane ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
.transfer-pane li { display: flex; justify-content: space-between; gap: var(--gutter-xs); padding: 4px; }
.stitch-affix { min-width: 0; }
.stitch-affix.sticky { position: sticky; z-index: 10; }
.stitch-empty-permission { align-items: center; text-align: center; }
.stitch-verification-badge { display: inline-flex; align-items: center; gap: 4px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-full); padding: 3px 8px; font-size: 12px; color: var(--on-surface-variant); }
.stitch-verification-badge.verification-verified { color: var(--success); border-color: var(--success); }
.stitch-verification-badge.verification-pending { color: var(--warning); border-color: var(--warning); }
.stitch-verification-badge.verification-rejected, .stitch-verification-badge.verification-error { color: var(--error); border-color: var(--error); }
.stitch-pricing-card { display: flex; flex-direction: column; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); padding: var(--gutter-lg); background: var(--surface-container-lowest); min-width: 0; }
.stitch-pricing-card.featured { border-color: var(--primary); box-shadow: inset 0 0 0 1px var(--primary); }
.pricing-price { display: flex; align-items: baseline; gap: var(--gutter-xs); }
.pricing-price strong { font-family: var(--font-headline); font-size: 28px; }
.pricing-features { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; color: var(--on-surface-variant); font-size: 13px; }
.stitch-watermark { position: relative; overflow: hidden; min-width: 0; }
.watermark-content { position: relative; z-index: 1; }
.watermark-text { position: absolute; inset: 0; display: grid; place-items: center; transform: rotate(-18deg); color: var(--on-surface-variant); opacity: 0.15; font-size: 28px; font-weight: 700; pointer-events: none; z-index: 2; }
.stitch-image-preview { min-width: 0; }
.image-preview-trigger { border: none; background: transparent; padding: 0; cursor: zoom-in; max-width: 100%; }
.image-preview-trigger img { max-width: 100%; width: 240px; aspect-ratio: 1; object-fit: cover; border-radius: var(--rounded-md); }
.image-preview-overlay { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; background: rgba(0,0,0,0.72); padding: var(--gutter-lg); }
.image-preview-large { max-width: min(90vw, 960px); max-height: 90vh; border-radius: var(--rounded-md); }
.image-preview-close { position: absolute; top: var(--gutter-md); right: var(--gutter-md); color: white; }
.stitch-device-frame-switcher { display: inline-flex; gap: 4px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); padding: 4px; flex-wrap: wrap; }
.stitch-device-frame-switcher button { border: none; background: transparent; color: var(--on-surface-variant); border-radius: var(--rounded-sm); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.stitch-device-frame-switcher button.active { background: var(--surface-container-low); color: var(--primary); }
.stitch-diff-viewer { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; min-width: 0; }
.diff-head { display: flex; justify-content: space-between; gap: var(--gutter-sm); padding: var(--gutter-sm); background: var(--surface-container-low); }
.diff-body { margin: 0; padding: var(--gutter-sm); background: var(--inverse-surface); color: var(--inverse-on-surface); font-family: var(--font-code); font-size: 12px; white-space: pre-wrap; overflow-wrap: anywhere; max-height: 260px; overflow: auto; }
.diff-body code { display: block; white-space: pre-wrap; overflow-wrap: anywhere; min-width: 0; }
.diff-add { color: var(--success); }
.diff-remove { color: var(--error); }
.diff-context { color: var(--on-surface-variant); }
.stitch-popover { position: relative; display: inline-flex; }
.stitch-popover-trigger { border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); background: var(--surface-container-low); color: var(--on-surface); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.stitch-popover-panel { position: absolute; z-index: 30; top: calc(100% + 6px); left: 0; min-width: min(240px, 100%); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container); padding: var(--gutter-md); box-shadow: 0 10px 24px rgba(0,0,0,0.18); }
.stitch-action-sheet { border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); background: var(--surface-container); padding: var(--gutter-md); max-width: 100%; }
.stitch-action-sheet-panel { display: flex; flex-direction: column; gap: var(--gutter-xs); }
.action-sheet-title { text-align: center; color: var(--on-surface-variant); font-size: 12px; padding: var(--gutter-xs); }
.action-sheet-item, .action-sheet-cancel { border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); background: var(--surface-container-lowest); color: var(--on-surface); padding: var(--gutter-md); cursor: pointer; }
.action-sheet-cancel { margin-top: var(--gutter-xs); }
.stitch-floating-action-button { width: 48px; height: 48px; border: none; border-radius: var(--rounded-full); background: var(--primary); color: var(--on-primary); display: inline-flex; align-items: center; justify-content: center; cursor: pointer; box-shadow: 0 8px 24px rgba(0,0,0,0.2); }
.stitch-floating-toolbar { display: inline-flex; align-items: center; gap: 4px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-full); background: var(--surface-container); padding: 4px; max-width: 100%; flex-wrap: wrap; }
.stitch-floating-toolbar button { border: none; border-radius: var(--rounded-full); background: transparent; color: var(--on-surface); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.stitch-split-button { position: relative; display: inline-flex; align-items: stretch; }
.split-button-main, .split-button-toggle { border: none; background: var(--primary); color: var(--on-primary); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.split-button-main { border-radius: var(--rounded-btn) 0 0 var(--rounded-btn); }
.split-button-toggle { border-radius: 0 var(--rounded-btn) var(--rounded-btn) 0; border-left: 1px solid rgba(255,255,255,0.25); }
.stitch-split-button .stitch-dropdown-menu { position: absolute; top: calc(100% + 4px); left: 0; }
.stitch-shortcut-bar { display: flex; gap: var(--gutter-md); flex-wrap: wrap; align-items: center; }
.shortcut-item { display: inline-flex; align-items: center; gap: var(--gutter-xs); color: var(--on-surface-variant); font-size: 12px; }
.stitch-prompt-input { display: grid; grid-template-columns: 1fr; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); padding: var(--gutter-md); min-width: 0; }
.stitch-prompt-input button { justify-self: end; }
.stitch-countdown { display: flex; flex-direction: column; gap: var(--gutter-sm); }
.countdown-grid { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: var(--gutter-xs); }
.countdown-block { display: flex; flex-direction: column; align-items: center; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm); background: var(--surface-container-low); }
.countdown-block strong { font-family: var(--font-headline); font-variant-numeric: tabular-nums; }
.countdown-block small { color: var(--on-surface-variant); }
.stitch-terminal { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; min-width: 0; max-width: 100%; }
.terminal-head { display: flex; justify-content: space-between; gap: var(--gutter-sm); padding: var(--gutter-sm); background: var(--surface-container-low); }
.terminal-lines { border-radius: 0; max-height: 240px; min-width: 0; max-width: 100%; display: block; white-space: pre-wrap; overflow-wrap: anywhere; }
.terminal-lines code { white-space: pre-wrap; overflow-wrap: anywhere; min-width: 0; }
.stitch-log-stream { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-md); min-width: 0; }
.log-stream-body { margin-top: var(--gutter-sm); max-height: 240px; overflow: auto; font-family: var(--font-code); font-size: 12px; background: var(--inverse-surface); color: var(--inverse-on-surface); border-radius: var(--rounded-sm); padding: var(--gutter-sm); }
.log-line { display: grid; grid-template-columns: 32px 1fr; gap: var(--gutter-sm); margin: 0; padding: 2px 0; }
.log-index { color: var(--outline); }
.stitch-chat-bubble { max-width: min(520px, 100%); border: 1px solid var(--outline-variant); border-radius: var(--rounded-lg); padding: var(--gutter-sm) var(--gutter-md); }
.stitch-chat-bubble.user { margin-left: auto; background: var(--primary); color: var(--on-primary); }
.stitch-chat-bubble.assistant { background: var(--surface-container); color: var(--on-surface); }
.chat-bubble-message { margin: 4px 0 0; }
.stitch-avatar-group { display: flex; align-items: center; }
.stitch-avatar-group .stitch-avatar { margin-left: -6px; border: 2px solid var(--surface); }
.stitch-avatar-group .stitch-avatar:first-child { margin-left: 0; }
.avatar-extra { background: var(--surface-container-high); }
.stitch-metric-ring { display: flex; flex-direction: column; align-items: center; gap: var(--gutter-xs); color: var(--on-surface); }
.stitch-sync-status { display: flex; align-items: center; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm); min-width: 0; }
.stitch-sync-status.sync-error { border-color: var(--error); }
.stitch-sync-status.sync-pending, .stitch-sync-status.sync-syncing { border-color: var(--warning); }
.stitch-release-notes { display: flex; flex-direction: column; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-md); }
.release-notes-list { margin: 0; padding-left: var(--gutter-lg); display: flex; flex-direction: column; gap: 4px; }
.stitch-sidebar { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; }
.sidebar-menu { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
.stitch-navbar { display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-md); flex-wrap: wrap; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm) var(--gutter-md); min-width: 0; }
.navbar-items, .navbar-actions, .stitch-quick-filter-pills, .stitch-filter-bar { display: flex; align-items: center; gap: var(--gutter-xs); flex-wrap: wrap; }
.navbar-link, .bottom-nav-item, .quick-filter-pill { border: 1px solid transparent; background: transparent; color: var(--on-surface-variant); border-radius: var(--rounded-btn); padding: var(--gutter-xs) var(--gutter-sm); cursor: pointer; }
.navbar-link.active, .bottom-nav-item.active, .quick-filter-pill.active { background: var(--surface-container-low); color: var(--primary); border-color: var(--outline-variant); }
.stitch-bottom-nav { display: grid; grid-template-columns: repeat(auto-fit, minmax(80px, 1fr)); gap: 4px; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: 4px; }
.stitch-anchor { display: flex; flex-direction: column; gap: 4px; }
.anchor-link { color: var(--on-surface-variant); text-decoration: none; padding: 4px 8px; border-left: 2px solid transparent; }
.anchor-link.active { color: var(--primary); border-left-color: var(--primary); }
.stitch-app-shell { display: grid; grid-template-columns: 180px 1fr; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); overflow: hidden; min-width: 0; }
.app-shell-sidebar { background: var(--surface-container-low); padding: var(--gutter-sm); border-right: 1px solid var(--outline-variant); }
.app-shell-main { display: flex; flex-direction: column; min-width: 0; }
.app-shell-header, .app-shell-footer { padding: var(--gutter-sm) var(--gutter-md); border-bottom: 1px solid var(--outline-variant); }
.app-shell-footer { border-bottom: none; border-top: 1px solid var(--outline-variant); }
.app-shell-content { padding: var(--gutter-md); }
.stitch-back-top { border: 1px solid var(--outline-variant); border-radius: var(--rounded-full); background: var(--surface-container); color: var(--on-surface); width: 40px; height: 40px; cursor: pointer; }
.stitch-filter-bar { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-sm); min-width: 0; }
.stitch-filter-bar input { flex: 1; min-width: min(180px, 100%); }
.stitch-split-pane { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; max-width: 100%; }
.split-pane-head { display: flex; align-items: center; justify-content: space-between; }
.split-pane-body { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gutter-md); min-width: 0; }
.stitch-split-pane.vertical .split-pane-body { grid-template-columns: 1fr; }
.split-pane-side { min-width: 0; border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-md); }
.stitch-carousel { display: grid; grid-template-columns: auto 1fr auto; gap: var(--gutter-sm); align-items: center; min-width: 0; }
.carousel-control { border: 1px solid var(--outline-variant); border-radius: var(--rounded-full); background: var(--surface-container-low); color: var(--on-surface); width: 32px; height: 32px; cursor: pointer; }
.carousel-stage { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); padding: var(--gutter-md); text-align: center; min-width: 0; }
.carousel-indicators { grid-column: 1 / -1; display: flex; justify-content: center; gap: 6px; }
.carousel-indicators button { width: 8px; height: 8px; border: none; border-radius: var(--rounded-full); background: var(--outline-variant); padding: 0; cursor: pointer; }
.carousel-indicators button.selected { background: var(--primary); }
.stitch-banner { display: flex; align-items: flex-start; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-low); padding: var(--gutter-md); min-width: 0; }
.stitch-banner p { margin: 4px 0 0; color: var(--on-surface-variant); }
.banner-body { flex: 1; min-width: 0; }
.banner-actions { display: flex; gap: var(--gutter-xs); flex-wrap: wrap; }
.stitch-banner.banner-success { border-color: var(--success); }
.stitch-banner.banner-warning { border-color: var(--warning); }
.stitch-banner.banner-error { border-color: var(--error); }
.stitch-notification-center { position: relative; min-width: 0; }
.notification-trigger { display: inline-flex; align-items: center; gap: var(--gutter-xs); border: 1px solid var(--outline-variant); border-radius: var(--rounded-btn); background: var(--surface-container-lowest); color: var(--on-surface); padding: var(--gutter-sm) var(--gutter-md); cursor: pointer; }
.notification-count { border-radius: var(--rounded-full); background: var(--primary); color: var(--on-primary); padding: 0 6px; font-size: 11px; }
.notification-panel { display: flex; flex-direction: column; gap: var(--gutter-sm); border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container); padding: var(--gutter-md); margin-top: var(--gutter-xs); min-width: min(320px, 100%); }
.notification-head { display: flex; justify-content: space-between; align-items: center; }
.notification-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
.stitch-divider { display: flex; align-items: center; gap: var(--gutter-sm); width: 100%; min-height: 1px; border-top: 1px solid var(--outline-variant); color: var(--on-surface-variant); font-size: 12px; }
.stitch-divider.vertical { width: 1px; min-height: 32px; border-top: none; border-left: 1px solid var(--outline-variant); }
.divider-label { white-space: nowrap; }
.stitch-list, .stitch-descriptions, .stitch-key-value, .stitch-stat-card, .stitch-statistic-trend, .stitch-timeline { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; max-width: 100%; }
.stitch-list-items { margin: 0; padding-left: var(--gutter-lg); display: flex; flex-direction: column; gap: 4px; }
.descriptions-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--gutter-sm); margin: 0; }
.description-item { min-width: 0; }
.description-item dt, .key-value-key { color: var(--on-surface-variant); font-size: 12px; }
.description-item dd { margin: 4px 0 0; color: var(--on-surface); overflow-wrap: anywhere; }
.key-value-list { display: flex; flex-direction: column; gap: 4px; }
.key-value-row { display: flex; justify-content: space-between; gap: var(--gutter-md); padding: 6px 0; border-bottom: 1px solid var(--outline-variant); min-width: 0; }
.key-value-value { color: var(--on-surface); overflow-wrap: anywhere; }
.stitch-stat-card { border: 1px solid var(--outline-variant); border-radius: var(--rounded-md); background: var(--surface-container-lowest); padding: var(--gutter-md); }
.stat-card-value { font-family: var(--font-headline); font-size: 24px; font-variant-numeric: tabular-nums; color: var(--on-surface); }
.stat-card-trend, .statistic-trend-delta { color: var(--primary); font-size: 12px; }
.statistic-trend-head { display: flex; justify-content: space-between; gap: var(--gutter-sm); }
.stitch-statistic-trend.trend-down .statistic-trend-delta { color: var(--error); }
.stitch-statistic-trend.trend-neutral .statistic-trend-delta { color: var(--on-surface-variant); }
.stitch-sparkline { color: var(--primary); max-width: 100%; }
.timeline-list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--gutter-md); }
.timeline-list li { display: grid; grid-template-columns: 12px 1fr; gap: var(--gutter-sm); align-items: start; }
.timeline-dot { width: 8px; height: 8px; border-radius: var(--rounded-full); background: var(--primary); margin-top: 6px; }
.timeline-content { color: var(--on-surface); }

/* Calendar + date/time extensions */
.stitch-calendar { display: flex; flex-direction: column; gap: var(--gutter-sm); min-width: 0; max-width: 100%; }
.calendar-head { display: flex; align-items: center; justify-content: space-between; gap: var(--gutter-sm); }
.calendar-head button { border: 1px solid var(--outline-variant); border-radius: var(--rounded-sm); background: var(--surface-container-low); color: var(--on-surface); cursor: pointer; padding: 4px 8px; }
.calendar-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 2px; min-width: 0; }
.calendar-weekdays { color: var(--on-surface-variant); font-size: 11px; text-align: center; padding: 4px 0; }
.calendar-day { border: none; background: transparent; color: var(--on-surface); border-radius: var(--rounded-sm); padding: 6px 0; cursor: pointer; font-size: 12px; }
.calendar-day:hover { background: var(--surface-container-low); }
.calendar-day.selected { background: var(--primary); color: var(--on-primary); }
.calendar-blank { min-height: 24px; }
.stitch-date-range-picker { display: grid; grid-template-columns: 1fr 1fr; gap: var(--gutter-sm); min-width: 0; }
.extended-demo { min-width: 0; }

/* Focus/disabled polish */
button:focus-visible, a:focus-visible, input:focus-visible, select:focus-visible, textarea:focus-visible {
    outline: 2px solid var(--primary);
    outline-offset: 2px;
}
button:disabled, input:disabled, select:disabled, textarea:disabled { opacity: 0.55; cursor: not-allowed; }
button.btn-primary:hover:not(:disabled), button.btn-outline:hover:not(:disabled), button.btn-ghost:hover:not(:disabled), .kit-btn:hover:not(:disabled), .choice:hover:not(:disabled) { filter: brightness(1.05); }

@media (max-width: 1100px) {
    .scaffold-shell { grid-template-columns: 200px 1fr; }
    .scaffold-term { grid-column: 1 / -1; border-left: none; border-top: 1px solid var(--outline-variant); }
    .wb-grid { grid-template-columns: 200px 1fr; }
    .wb-right { grid-column: 1 / -1; border-left: none; border-top: 1px solid var(--outline-variant); }
    .wb-nav, .wb-actions, .wb-top { flex-wrap: wrap; }
}

@media (max-width: 640px) {
    .app-header { flex-direction: column; align-items: stretch; }
    .app-shell { padding: 24px 16px 48px; }
    .scaffold-shell { grid-template-columns: 1fr; }
    .scaffold-side { border-right: none; border-bottom: 1px solid var(--outline-variant); }
    .scaffold-term { grid-column: auto; }
    .choice-grid { grid-template-columns: 1fr; }
    .tpl-grid { grid-template-columns: 1fr; }
    .web-portal-hero-grid { grid-template-columns: 1fr; }
    .web-portal-copy h1 { font-size: 28px; }
    .command-bar { flex-wrap: wrap; }
    .scaffold-actions { flex-direction: column; align-items: stretch; }
}
@media (max-width: 768px) {
    .scaffold-shell { grid-template-columns: 1fr; }
    .order-split, .order-kpis, .kpi-grid, .diag-grid { grid-template-columns: 1fr; }
    .order-pane { width: 100%; }
    .web-portal { padding: 16px; }
    .web-portal-hero-grid { grid-template-columns: 1fr; }
    .web-portal-sandbox-body { grid-template-columns: 1fr; }
    .web-portal-flow { grid-template-columns: 1fr; }
    .web-portal-nav-actions { width: 100%; }
    .component-docs-grid, .playground-grid { grid-template-columns: 1fr; }
    .wb-grid { grid-template-columns: 1fr; }
    .wb-left { border-right: none; border-bottom: 1px solid var(--outline-variant); }
    .wb-right { border-top: 1px solid var(--outline-variant); }
    .wb-center { padding: 16px; }
    .wb-preview-body { grid-template-columns: 1fr; }
    .wb-top { padding: 12px 16px; }
    .stitch-date-range-picker { grid-template-columns: 1fr; }
    .descriptions-grid { grid-template-columns: 1fr; }
    .split-pane-body { grid-template-columns: 1fr; }
    .stitch-app-shell { grid-template-columns: 1fr; }
    .app-shell-sidebar { border-right: none; border-bottom: 1px solid var(--outline-variant); }
    .kanban-board { grid-template-columns: 1fr; }
    .stitch-transfer { grid-template-columns: 1fr; }
    .env-editor-row { grid-template-columns: 1fr; }
    .stitch-cascade-select { grid-template-columns: 1fr; }
    .cropper-controls { grid-template-columns: 1fr 1fr; }
}

@media (min-width: 769px) and (max-width: 1024px) {
    .scaffold-shell { grid-template-columns: 200px 1fr; }
    .order-kpis, .kpi-grid { grid-template-columns: repeat(2, 1fr); }
    .order-split, .diag-grid { grid-template-columns: 1fr; }
    .web-portal-flow { grid-template-columns: repeat(2, 1fr); }
    .web-portal-sandbox-body { grid-template-columns: 1fr; }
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
            assert!(BASE_CSS.contains(class), "缺少样式 {class}");
        }
        // .notice-warning 已补齐规则（见 base_css_defines_notice_warning_rule）。
    }

    #[test]
    fn base_css_defines_notice_warning_rule() {
        // 回归：NoticeKind::Warning 输出 notice-warning，若 BASE_CSS 无对应规则，
        // 调用方只能靠 .notice 基类兜底，警告与普通的视觉区分丢失。
        assert!(
            BASE_CSS.contains(".notice-warning"),
            "BASE_CSS 缺少 .notice-warning 规则，与 NoticeKind::Warning.as_str() 不一致"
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
            BASE_CSS.contains(&format!(".{class}")),
            "BASE_CSS 缺少 .{class} 规则，与 TicketStatusBadge 输出不一致"
        );
    }

    #[test]
    fn form_shell_css_classes_exist() {
        // FormShell 依赖的 class 必须在 BASE_CSS 中定义，避免样式漏加。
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
            assert!(BASE_CSS.contains(class), "缺少样式 {class}");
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
        // texts[0] is the rendered <style> body (Collector collapses its
        // whitespace when collecting template text); pin the rest exactly.
        let rendered_texts: Vec<&str> = out.texts[1..].iter().map(String::as_str).collect();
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
        // texts[0] is the <style> body; pin the remaining texts exactly.
        let rendered_texts: Vec<&str> = out.texts[1..].iter().map(String::as_str).collect();
        assert_eq!(rendered_texts, vec!["kid", "S", "T"]);
    }

    #[test]
    fn login_screen_exact_classes_and_texts() {
        let out = rendered(render_login_screen);
        assert_eq!(
            out.classes,
            vec!["login-shell", "login-card", "login-title", "login-subtitle"]
        );
        // texts[0] is the <style> body; pin the remaining texts exactly.
        let rendered_texts: Vec<&str> = out.texts[1..].iter().map(String::as_str).collect();
        assert_eq!(rendered_texts, vec!["表单区", "欢迎回来", "登录"]);
    }

    // ---- Badge classes: every variant produced by ui-components badges ----
    // These pin the contract between shared-types `as_str()` output and
    // BASE_CSS rules consumed at runtime, including the round19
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
                BASE_CSS.contains(&format!(".{class} "))
                    || BASE_CSS.contains(&format!(".{class},"))
                    || BASE_CSS.contains(&format!(".{class} {{"))
                    || BASE_CSS.contains(&format!(".{class}, ."))
                    || BASE_CSS.contains(&format!(".{class} {{")),
                "BASE_CSS 缺少 .{class} 规则（status={status:?}）"
            );
        }
        // Round19 regression pinpoint: the underscore form is what
        // TicketStatusBadge emits; the hyphen form must also be styled
        // (shared rule) so neither spelling is unstyled.
        assert!(BASE_CSS.contains(".badge-in_progress"));
        assert!(BASE_CSS.contains(".badge-in-progress"));
        assert!(
            BASE_CSS.contains(".badge-in-progress, .badge-in_progress {"),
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
                BASE_CSS.contains(&format!(".{class} {{")),
                "BASE_CSS 缺少 .{class} 规则（status={status:?}）"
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
                BASE_CSS.contains(&format!(".{class} {{")),
                "BASE_CSS 缺少 .{class} 规则（role={role:?}）"
            );
        }
    }

    #[test]
    fn base_css_defines_badge_base_rule_exact() {
        assert!(
            BASE_CSS.contains(".badge {"),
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
        // BASE_CSS must style that exact class (checked above too).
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
        assert!(BASE_CSS.contains(".notice {"));
        assert!(BASE_CSS.contains(".notice-error {"));
        assert!(BASE_CSS.contains(".notice-warning {"));
        assert!(BASE_CSS.contains(".notice-detail {"));
        assert!(BASE_CSS.contains(".notice-info {"));
        assert!(BASE_CSS.contains(".notice-message {"));
        // Warning must carry a warning border, not just exist.
        let warning_rule = BASE_CSS
            .split(".notice-warning {")
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .expect(".notice-warning rule must close");
        assert!(
            warning_rule.contains("var(--warning)"),
            "notice-warning 规则应使用 warning 边框, got: {warning_rule}"
        );
        let error_rule = BASE_CSS
            .split(".notice-error {")
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .expect(".notice-error rule must close");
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
        assert!(BASE_CSS.contains(".nav-link.active {"));
        assert!(BASE_CSS.contains(".nav-link:hover {"));
        assert!(BASE_CSS.contains(".empty {"));
        assert!(BASE_CSS.contains(".app-shell {"));
        assert!(BASE_CSS.contains(".app-nav {"));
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
    fn css_rule_body(selector: &str) -> Option<String> {
        BASE_CSS
            .split(selector)
            .nth(1)
            .and_then(|rest| rest.split('}').next())
            .map(|body| body.to_string())
    }

    #[test]
    fn notice_base_and_detail_css_rule_bodies_are_exact() {
        // Branch: .notice base body + .notice-detail body content.
        let base = css_rule_body(".notice {");
        assert!(base.is_some());
        match base {
            Some(body) => {
                assert!(
                    body.contains("border-radius: var(--rounded-md)"),
                    "body={body}"
                );
                assert!(body.contains("line-height: 1.6"), "body={body}");
            }
            None => {}
        }
        let detail = css_rule_body(".notice-detail {");
        assert!(detail.is_some());
        match detail {
            Some(body) => {
                assert!(
                    body.contains("color: var(--on-surface-variant)"),
                    "body={body}"
                );
                assert!(body.contains("font-size: 13px"), "body={body}");
            }
            None => {}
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
            let body = css_rule_body(selector);
            assert!(body.is_some(), "missing rule {selector}");
            match body {
                Some(found) => assert!(
                    found.contains(needle),
                    "rule {selector} should contain {needle:?}, body={found}"
                ),
                None => {}
            }
        }
    }

    #[test]
    fn pager_css_rule_bodies_are_exact() {
        // Branch: pager disabled/hover states (user-visible gating).
        let disabled = css_rule_body(".pager button:disabled {");
        assert!(disabled.is_some());
        match disabled {
            Some(body) => {
                assert!(body.contains("opacity: 0.4"), "body={body}");
                assert!(body.contains("cursor: not-allowed"), "body={body}");
            }
            None => {}
        }
        let hover = css_rule_body(".pager button:hover:not(:disabled) {");
        assert!(hover.is_some());
        match hover {
            Some(body) => assert!(
                body.contains("background: var(--surface-container-high)"),
                "body={body}"
            ),
            None => {}
        }
        assert!(BASE_CSS.contains(".app-header {"));
        assert!(BASE_CSS.contains(".app-subtitle {"));
    }
}

/// 无业务语义的表单布局包装：登录页等表单类页面复用它以获得统一的暗色外观。
#[component]
pub fn FormShell(title: String, subtitle: String, children: Element) -> Element {
    rsx! {
        style { {BASE_CSS} }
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
