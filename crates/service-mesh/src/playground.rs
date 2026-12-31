use dioxus::prelude::*;
use shared_types::{Role, ServiceStatus, TicketStatus};
use ui_components::*;

use crate::web_ui::{WebSubnav, WebTab};

/// `one Web 在线演练场`：31 类核心 + extended 组件可交互 sandbox（本地 WASM，无外部服务）。
#[component]
pub fn Playground() -> Element {
    let mut text = use_signal(|| "Dioxus".to_string());
    let mut selected = use_signal(|| "desktop".to_string());
    let mut selected_multi = use_signal(|| "desktop,web".to_string());
    let mut placeholder_selected = use_signal(String::new);
    let mut checked = use_signal(|| true);
    let mut radio_value = use_signal(|| "desktop".to_string());
    let mut slider_value = use_signal(|| "42".to_string());
    let mut slider_error_value = use_signal(|| "18".to_string());
    let mut slider_disabled_value = use_signal(|| "60".to_string());
    let mut date_value = use_signal(|| "2026-12-07".to_string());
    let mut active_tab = use_signal(|| "desktop".to_string());
    let mut open_dropdown = use_signal(|| false);
    let mut open_dropdown_menu = use_signal(|| false);
    let mut open_accordion = use_signal(|| true);
    let mut open_drawer = use_signal(|| false);
    let mut open_modal = use_signal(|| false);
    let mut open_modal_sm = use_signal(|| false);
    let mut open_modal_lg = use_signal(|| false);
    let mut open_modal_non_modal = use_signal(|| false);
    let mut last_event = use_signal(|| "就绪".to_string());
    let mut palette_open = use_signal(|| false);
    let mut palette_query = use_signal(String::new);
    let mut page = use_signal(|| 1);
    let mut table_page = use_signal(|| 1_u32);
    let mut textarea_value = use_signal(|| "多行输入…".to_string());
    let mut server_pending = use_signal(|| false);
    let mut confirm_open = use_signal(|| false);
    let mut copy_copied = use_signal(|| false);
    let mut number_value = use_signal(|| 8_i64);
    let mut segmented = use_signal(|| "desktop".to_string());
    let mut otp_value = use_signal(String::new);
    let mut password_value = use_signal(String::new);
    let mut tag_input = use_signal(String::new);
    let mut tags = use_signal(|| vec!["WAL".to_string(), "Dioxus".to_string()]);
    let mut rating = use_signal(|| 4_u32);
    let mut calendar_value = use_signal(|| "2026-12-08".to_string());
    let mut calendar_month = use_signal(|| "2026-12".to_string());
    let mut range_start = use_signal(|| "2026-12-08".to_string());
    let mut range_end = use_signal(|| "2026-12-15".to_string());
    let mut time_value = use_signal(|| "09:30".to_string());
    let mut stepper_value = use_signal(|| 3_i64);
    let mut carousel = use_signal(|| 0_usize);
    let mut notifications_open = use_signal(|| false);
    let mut banner_visible = use_signal(|| true);
    let mut notification_items =
        use_signal(|| vec!["构建完成".to_string(), "WASM 体检通过".to_string()]);
    let mut nav_active = use_signal(|| "组件".to_string());
    let mut filter_active = use_signal(|| "全部".to_string());
    let mut filter_query = use_signal(String::new);
    let mut popover_open = use_signal(|| false);
    let mut action_sheet_open = use_signal(|| false);
    let mut split_open = use_signal(|| false);
    let mut prompt_value = use_signal(String::new);
    let mut image_preview_open = use_signal(|| false);
    let mut device_frame = use_signal(|| "Desktop".to_string());
    let mut color_value = use_signal(|| "#95002A".to_string());
    let mut transfer_left = use_signal(|| vec!["A".to_string(), "B".to_string(), "C".to_string()]);
    let mut transfer_right = use_signal(|| vec!["D".to_string()]);
    let mut credit_card = use_signal(String::new);
    let mut cron_value = use_signal(|| "0 9 * * *".to_string());
    let mut env_items =
        use_signal(|| vec![("API_BASE".to_string(), "http://127.0.0.1".to_string())]);
    let mut permission_grants = use_signal(|| vec!["admin:users".to_string()]);
    let mut swipe_open = use_signal(|| false);
    let mut pull_refreshing = use_signal(|| false);
    let mut address_value = use_signal(|| "杭州西湖区".to_string());
    let mut cascade_primary = use_signal(|| "浙江".to_string());
    let mut cascade_secondary = use_signal(|| "杭州".to_string());
    let mut crop_rect = use_signal(|| CropRect::new(10.0, 10.0, 80.0, 80.0));
    let mut infinite_items = use_signal(|| {
        vec![
            "Item 1".to_string(),
            "Item 2".to_string(),
            "Item 3".to_string(),
        ]
    });
    let mut mention_value = use_signal(String::new);
    let mut mention_open = use_signal(|| false);
    let mut rich_text = use_signal(|| "Rich text".to_string());
    let mut tour_open = use_signal(|| false);
    let mut tour_step = use_signal(|| 0_usize);

    let platforms = vec![
        "desktop".to_string(),
        "mobile".to_string(),
        "web".to_string(),
    ];
    let table_headers = vec!["平台".to_string(), "状态".to_string()];
    let mut table_selected_rows = use_signal(Vec::<usize>::new);
    let mut table_sorted_column = use_signal(String::new);
    let mut table_sort_direction = use_signal(|| "asc".to_string());
    let mut icon_tab = use_signal(|| "桌面端".to_string());
    let mut checked_standard = use_signal(|| false);
    let mut open_accordion_group = use_signal(|| false);
    let mut date_error_value = use_signal(|| "2026-12-09".to_string());
    let mut date_disabled_value = use_signal(|| "2026-12-10".to_string());
    let mut time_error_value = use_signal(|| "23:45".to_string());
    let mut time_disabled_value = use_signal(|| "08:15".to_string());
    let mut confirm_default_open = use_signal(|| false);
    let mut pull_refreshing_held = use_signal(|| true);
    let mut table_rows = vec![
        vec!["Desktop".to_string(), "ok".to_string()],
        vec!["Mobile".to_string(), "ok".to_string()],
        vec!["Web".to_string(), "ok".to_string()],
    ];
    let table_row_count = table_rows.len();
    let table_sorted = table_sorted_column();
    if !table_sorted.is_empty() {
        if let Some(column_index) = table_headers
            .iter()
            .position(|header| header == &table_sorted)
        {
            table_rows.sort_by(|a, b| a[column_index].cmp(&b[column_index]));
            if table_sort_direction() == "desc" {
                table_rows.reverse();
            }
        }
    }
    let crumbs = vec!["首页".to_string(), "组件".to_string(), "演练场".to_string()];
    let command_items = vec![
        "one doctor --web --wasm".to_string(),
        "查看 31 类核心 + extended 覆盖报告".to_string(),
        "生成工程脚手架".to_string(),
        "运行 API 体检".to_string(),
    ];
    let code_sample = r#"#[component]
pub fn Button() -> Element {
    rsx! { button { "Primary" } }
}"#
    .to_string();
    let table_all_rows = [
        vec!["Desktop".to_string(), "ok".to_string()],
        vec!["Web".to_string(), "ok".to_string()],
        vec!["Mobile".to_string(), "pending".to_string()],
        vec!["Server".to_string(), "ok".to_string()],
    ];
    let table_page_size: u32 = 2;
    let table_total_pages: u32 = 2;
    let table_start = ((table_page().saturating_sub(1)) * table_page_size) as usize;
    let table_paged_rows: Vec<Vec<String>> = table_all_rows
        .iter()
        .skip(table_start)
        .take(table_page_size as usize)
        .cloned()
        .collect();

    rsx! {
        main { class: "playground scaffold-shell playground-shell",
            onkeydown: move |evt| {
                let key = match evt.key() {
                    dioxus::html::Key::Character(character) => character.to_lowercase(),
                    _ => String::new(),
                };
                let modifiers = evt.modifiers();
                if key == "k"
                    && (modifiers.contains(dioxus::html::Modifiers::CONTROL)
                        || modifiers.contains(dioxus::html::Modifiers::META))
                {
                    evt.prevent_default();
                    let value = palette_open();
                    palette_open.set(!value);
                }
            },
            aside { class: "scaffold-side",
                WebSubnav { active: WebTab::Playground }
                h1 { "在线演练场" }
                p { class: "kpi-note", "31 类核心 + extended · controlled props · `EventHandler`." }
                pre { class: "terminal", "{last_event}" }
            }

            section { class: "scaffold-main playground-grid",
                article { class: "card primitive-demo",
                    h2 { "button" }
                    Button { label: "触发事件".to_string(), onclick: move |_| last_event.set("Button onclick".to_string()) }
                    Button { label: "查看文档".to_string(), variant: Some("secondary".to_string()), onclick: move |_| last_event.set("Button secondary".to_string()) }
                    Button { label: "幽灵按钮".to_string(), variant: Some("ghost".to_string()), onclick: move |_| last_event.set("Button ghost".to_string()) }
                    Button { label: "危险操作".to_string(), variant: Some("danger".to_string()), onclick: move |_| last_event.set("Button danger".to_string()) }
                    Button { label: "复制代码".to_string(), variant: Some("icon".to_string()), icon: Some("content_copy".to_string()), onclick: move |_| last_event.set("Button icon".to_string()) }
                    Button { label: "运行 dx serve".to_string(), variant: Some("with-icon".to_string()), icon: Some("terminal".to_string()), onclick: move |_| last_event.set("Button with-icon".to_string()) }
                    Button { label: "加载中".to_string(), loading: Some(true) }
                    Button { label: "编译中".to_string(), disabled: Some(true) }
                    Button { label: "小号".to_string(), variant: Some("secondary".to_string()), size: Some("sm".to_string()) }
                    Button { label: "大号".to_string(), size: Some("lg".to_string()) }
                }
                article { class: "card primitive-demo",
                    h2 { "dropdown" }
                    Dropdown {
                        label: "更多".to_string(),
                        items: platforms.clone(),
                        open: open_dropdown(),
                        ontoggle: move |value| { open_dropdown.set(value); last_event.set(format!("Dropdown ontoggle: {value}")); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "badge" }
                    Badge { label: "31 core + extended".to_string() }
                    Badge { label: "warning".to_string(), variant: Some("warning".to_string()) }
                    Badge { label: "error".to_string(), variant: Some("error".to_string()) }
                }
                article { class: "card primitive-demo",
                    h2 { "avatar" }
                    Avatar { label: "Alice".to_string(), initials: Some("AL".to_string()) }
                }
                article { class: "card primitive-demo",
                    h2 { "input" }
                    Input {
                        label: "名称".to_string(),
                        value: text(),
                        placeholder: "输入…".to_string(),
                        oninput: move |value: String| { text.set(value.clone()); last_event.set(format!("Input oninput: {value}")); },
                    }
                    Input {
                        label: "只读示例".to_string(),
                        value: "readonly".to_string(),
                        placeholder: String::new(),
                        readonly: Some(true),
                        oninput: move |_| {},
                    }
                    Input {
                        label: "错误示例".to_string(),
                        value: "bad".to_string(),
                        placeholder: "输入…".to_string(),
                        error: Some("格式不正确".to_string()),
                        oninput: move |_| {},
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "select" }
                    Select {
                        label: "平台".to_string(),
                        value: selected(),
                        options: platforms.clone(),
                        onchange: move |value: String| { selected.set(value.clone()); last_event.set(format!("Select onchange: {value}")); },
                    }
                    Select {
                        label: "禁用示例".to_string(),
                        value: "Web".to_string(),
                        options: platforms.clone(),
                        disabled: Some(true),
                        onchange: move |_| {},
                    }
                    Select {
                        label: "占位示例".to_string(),
                        value: placeholder_selected(),
                        options: platforms.clone(),
                        placeholder: Some("请选择平台".to_string()),
                        onchange: move |value: String| { placeholder_selected.set(value.clone()); last_event.set(format!("Select placeholder: {value}")); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "checkbox" }
                    Checkbox {
                        label: "启用".to_string(),
                        checked: checked(),
                        description: Some("带说明文案".to_string()),
                        onchange: move |value| { checked.set(value); last_event.set(format!("Checkbox onchange: {value}")); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "radio" }
                    Radio {
                        label: "Desktop".to_string(),
                        checked: radio_value() == "desktop",
                        name: "target".to_string(),
                        description: Some("推荐默认平台".to_string()),
                        onchange: move |_| { radio_value.set("desktop".to_string()); last_event.set("Radio onchange".to_string()); },
                    }
                    Radio {
                        label: "Mobile".to_string(),
                        checked: radio_value() == "mobile",
                        name: "target".to_string(),
                        onchange: move |_| { radio_value.set("mobile".to_string()); last_event.set("Radio onchange".to_string()); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "toggle" }
                    Toggle {
                        label: "深色模式".to_string(),
                        checked: checked(),
                        onchange: move |value| checked.set(value),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "slider" }
                    Slider {
                        label: "阈值".to_string(),
                        value: slider_value(),
                        min: Some("0".to_string()),
                        max: Some("100".to_string()),
                        oninput: move |value: String| { slider_value.set(value.clone()); last_event.set(format!("Slider oninput: {value}")); },
                        id: Some("slider-threshold".to_string()),
                        step: Some("4".to_string()),
                        show_value: Some(true),
                        description: Some("每 4 个单位调整阈值".to_string()),
                        ticks: Some(vec!["0".to_string(), "25".to_string(), "50".to_string(), "75".to_string(), "100".to_string()]),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "datepicker" }
                    DatePicker {
                        label: "日期".to_string(),
                        value: date_value(),
                        onchange: move |value: String| { date_value.set(value.clone()); last_event.set(format!("DatePicker onchange: {value}")); },
                        id: Some("date-picker-publish".to_string()),
                        required: Some(true),
                        description: Some("格式：YYYY/MM/DD".to_string()),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "card" }
                    Card { title: "Card".to_string(), subtitle: Some("基础容器".to_string()), p { "children slot" } }
                }
                article { class: "card primitive-demo",
                    h2 { "table" }
                    Table {
                        headers: table_headers,
                        rows: table_rows,
                        caption: Some("目标平台构建产物".to_string()),
                        empty_message: Some("暂无构建产物".to_string()),
                        variant: Some("sortable-selectable".to_string()),
                        id: Some("table-demo".to_string()),
                        selected_rows: table_selected_rows(),
                        ontoggle_row: Some(EventHandler::new(move |index: usize| {
                            let mut current = table_selected_rows();
                            if let Some(position) = current.iter().position(|row| *row == index) { current.remove(position); } else { current.push(index); }
                            current.sort_unstable();
                            table_selected_rows.set(current);
                        })),
                        ontoggle_all: Some(EventHandler::new(move |checked: bool| {
                            if checked { table_selected_rows.set((0..table_row_count).collect()); } else { table_selected_rows.set(Vec::new()); }
                        })),
                        sorted_column: if table_sorted.is_empty() { None } else { Some(table_sorted.clone()) },
                        sort_direction: Some(table_sort_direction()),
                        onsort: Some(EventHandler::new(move |column: String| {
                            table_selected_rows.set(Vec::new());
                            if table_sorted_column() == column {
                                table_sort_direction.set(if table_sort_direction() == "asc" { "desc".to_string() } else { "asc".to_string() });
                            } else {
                                table_sorted_column.set(column);
                                table_sort_direction.set("asc".to_string());
                            }
                        })),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "accordion" }
                    Accordion {
                        title: "Accordion".to_string(),
                        open: open_accordion(),
                        ontoggle: move |value| open_accordion.set(value),
                        id: Some("accordion-demo".to_string()),
                        description: Some("补充说明".to_string()),
                        p { "展开内容" }
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "tabs" }
                    Tabs {
                        items: platforms.clone(),
                        active: active_tab(),
                        onchange: move |value: String| { active_tab.set(value.clone()); last_event.set(format!("Tabs onchange: {value}")); },
                        id: Some("tabs-demo".to_string()),
                        aria_label: Some("目标编译平台".to_string()),
                    }
                    p { class: "kpi-note", "active: {active_tab}" }
                    Tabs {
                        items: vec!["桌面端".to_string(), "移动端".to_string()],
                        active: icon_tab(),
                        onchange: move |value| icon_tab.set(value),
                        id: Some("tabs-with-icon-demo".to_string()),
                        aria_label: Some("目标平台视口".to_string()),
                        variant: Some("with-icon".to_string()),
                        icons: Some(vec!["laptop_mac".to_string(), "smartphone".to_string()]),
                        panels: Some(vec!["当前预览：1280px 桌面端工作台布局。".to_string(), "当前预览：390px 移动端工作台布局。".to_string()]),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "breadcrumb" }
                    Breadcrumb { items: crumbs }
                }
                article { class: "card primitive-demo",
                    h2 { "drawer" }
                    Drawer {
                        title: "Drawer".to_string(),
                        open: open_drawer(),
                        ontoggle: move |value| open_drawer.set(value),
                        p { "抽屉内容" }
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "modal" }
                    Modal {
                        title: "Modal".to_string(),
                        open: open_modal(),
                        ontoggle: move |value| open_modal.set(value),
                        close_label: Some("关闭".to_string()),
                        actions: Some(rsx! {
                            Button { label: "取消".to_string(), variant: Some("ghost".to_string()), onclick: move |_| open_modal.set(false) }
                            Button { label: "确认".to_string(), onclick: move |_| { open_modal.set(false); last_event.set("Modal confirm".to_string()); } }
                        }),
                        p { "对话框内容" }
                    }
                    Modal {
                        title: "Modal sm".to_string(),
                        open: open_modal_sm(),
                        ontoggle: move |value| open_modal_sm.set(value),
                        size: Some("sm".to_string()),
                        p { "小尺寸对话框" }
                    }
                    Modal {
                        title: "Modal lg".to_string(),
                        open: open_modal_lg(),
                        ontoggle: move |value| open_modal_lg.set(value),
                        size: Some("lg".to_string()),
                        actions: Some(rsx! {
                            Button { label: "知道了".to_string(), onclick: move |_| open_modal_lg.set(false) }
                        }),
                        p { "大尺寸对话框内容" }
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "action-sheet / confirm-dialog / tour" }
                    ActionSheet {
                        title: "选择操作".to_string(),
                        items: vec!["编辑".to_string(), "分享".to_string()],
                        open: true,
                        onchoose: move |_value: String| {},
                        ontoggle: move |_open: bool| {},
                        component_id: Some("action-sheet-demo".to_string()),
                    }
                    ConfirmDialog {
                        title: "删除项目".to_string(),
                        description: "该操作不可恢复。".to_string(),
                        confirm_label: "删除".to_string(),
                        cancel_label: Some("取消".to_string()),
                        open: true,
                        destructive: Some(true),
                        ontoggle: move |_open: bool| {},
                        onconfirm: move |_evt: MouseEvent| {},
                        component_id: Some("confirm-dialog-demo".to_string()),
                    }
                    Tour {
                        steps: vec!["检查配置".to_string(), "确认发布".to_string()],
                        current: 0_usize,
                        open: true,
                        onchange: move |_step: usize| {},
                        ontoggle: move |_open: bool| {},
                        onfinish: None,
                        component_id: Some("tour-demo".to_string()),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "tooltip" }
                    Tooltip { label: "Tooltip".to_string(), tip: "提示".to_string() }
                }
                article { class: "card primitive-demo",
                    h2 { "toast" }
                    Toast { message: "已保存".to_string() }
                    Toast { message: "同步完成".to_string(), title: Some("信息".to_string()), variant: Some("info".to_string()) }
                    Toast { message: "请检查输入".to_string(), title: Some("警告".to_string()), variant: Some("warning".to_string()) }
                }
                article { class: "card primitive-demo",
                    h2 { "alert" }
                    Alert { message: "注意".to_string() }
                }
                article { class: "card primitive-demo",
                    h2 { "loading" }
                    Loading { label: "加载中".to_string() }
                }
                article { class: "card primitive-demo",
                    h2 { "skeleton" }
                    Skeleton {}
                }
                article { class: "card primitive-demo",
                    h2 { "commandpalette" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| palette_open.set(true), "打开 Cmd+K" }
                    CommandPalette {
                        query: palette_query(),
                        items: command_items.clone(),
                        open: palette_open(),
                        ontoggle: move |value| palette_open.set(value),
                        onquery: move |value| palette_query.set(value),
                        onchoose: move |value| { last_event.set(format!("CommandPalette onchoose: {value}")); palette_query.set(String::new()); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "pagination" }
                    Pagination { page: page(), total: 8, onchange: move |value| { page.set(value); last_event.set(format!("Pagination onchange: {value}")); }, page_size: Some(10), total_items: Some(48), class: Some("playground-pagination".to_string()), max_visible: Some(4) }
                }
                article { class: "card primitive-demo",
                    h2 { "codeblock" }
                    CodeBlock {
                        code: code_sample,
                        language: "rust".to_string(),
                        filename: "button.rs".to_string(),
                        oncopy: move |source: String| { spawn(async move { crate::workbench::copy_to_clipboard(&source).await; }); last_event.set("CodeBlock oncopy".to_string()); },
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "emptystate" }
                    EmptyState {
                        message: "暂无数据".to_string(),
                        detail: Some("运行体检或调整筛选条件。".to_string()),
                        action_label: Some("重试".to_string()),
                        onclick: Some(EventHandler::new(move |_| last_event.set("EmptyState onclick".to_string()))),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "textarea" }
                    Textarea {
                        label: "说明".to_string(),
                        value: textarea_value(),
                        placeholder: "多行输入…".to_string(),
                        rows: Some(4),
                        oninput: move |value| textarea_value.set(value),
                        description: Some("将自动写入 Cargo.toml 的 description 字段".to_string()),
                        id: Some("textarea-demo".to_string()),
                        max_length: Some(200),
                        show_counter: Some(true),
                    }
                    Textarea {
                        label: "错误示例".to_string(),
                        value: "".to_string(),
                        placeholder: "请输入内容".to_string(),
                        rows: Some(3),
                        oninput: move |_| {},
                        error: Some("此字段为必填".to_string()),
                        id: Some("textarea-error-demo".to_string()),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "fileupload" }
                    FileUpload { label: "上传".to_string(), accept: Some(".rs,.toml".to_string()), multiple: Some(true), onchange: move |value| last_event.set(format!("FileUpload onchange: {value}")), id: Some("file-upload-demo".to_string()), required: Some(true), description: Some("支持 PNG、SVG、JSON 或 WASM 产物".to_string()), error: None }
                    FileUpload {
                        label: "Dropzone".to_string(),
                        accept: Some(".png,.svg,.json,.wasm".to_string()),
                        multiple: Some(true),
                        onchange: move |value| last_event.set(format!("FileUpload Dropzone onchange: {value}")),
                        id: Some("file-upload-dropzone-demo".to_string()),
                        variant: Some("dropzone".to_string()),
                        hint: Some("支持 PNG、SVG、JSON 或 WASM 产物，单文件最大 20 MB".to_string()),
                    }
                }
                article { class: "card primitive-demo",
                    h2 { "contextmenu" }
                    ContextMenu { label: "右键 / 触发菜单".to_string(), items: command_items.clone(), open: open_drawer(), ontoggle: move |value| open_drawer.set(value), onchoose: move |value| last_event.set(format!("ContextMenu onchoose: {value}")) }
                }
                article { class: "card primitive-demo",
                    h2 { "serveraction" }
                    ServerAction { label: "运行体检".to_string(), pending: server_pending(), success: Some("全部通过".to_string()), onclick: Some(EventHandler::new(move |_| { server_pending.toggle(); last_event.set("ServerAction onclick".to_string()); })) }
                }

                article { class: "card extended-demo",
                    h2 { "confirmdialog" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| confirm_open.set(true), "打开 ConfirmDialog" }
                    ConfirmDialog {
                        title: "确认清空离线 WAL 队列？".to_string(),
                        description: "此操作将永久丢弃本地未同步变更，无法恢复。".to_string(),
                        confirm_label: "确认清空".to_string(),
                        cancel_label: Some("取消".to_string()),
                        open: confirm_open(),
                        destructive: Some(true),
                        ontoggle: move |value| confirm_open.set(value),
                        onconfirm: move |_| last_event.set("ConfirmDialog onconfirm".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "copybutton" }
                    CopyButton { label: "复制命令".to_string(), copied: copy_copied(), copied_label: Some("已复制".to_string()), onclick: move |_| copy_copied.toggle() }
                }
                article { class: "card extended-demo",
                    h2 { "searchbar" }
                    SearchBar { value: text(), placeholder: "搜索组件、命令或模板...".to_string(), oninput: move |value| text.set(value), onclear: Some(EventHandler::new(move |_| text.set(String::new()))) }
                }
                article { class: "card extended-demo",
                    h2 { "numberinput" }
                    NumberInput { label: "Worker 线程数".to_string(), value: number_value(), min: Some(0), max: Some(64), step: Some(1), onchange: move |value| number_value.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "progress" }
                    Progress { label: "WASM Release 压缩中".to_string(), value: 72, max: Some(100), description: Some("已完成核心工件压缩".to_string()), variant: Some("default".to_string()) }
                    Progress { label: "SQLite WAL 同步".to_string(), value: 100, max: Some(100), variant: Some("dark".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "steps" }
                    Steps { items: vec!["命名工程".to_string(), "选择平台".to_string(), "生成源码".to_string()], current: 1, aria_label: Some("脚手架步骤".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "segmentedcontrol" }
                    SegmentedControl { items: platforms.clone(), active: segmented(), onchange: move |value| segmented.set(value), aria_label: Some("目标平台".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "pageheader" }
                    PageHeader {
                        title: "全栈订单工作台".to_string(),
                        description: Some("管理本地 SQLite WAL 队列与远端实时同步状态。".to_string()),
                        badge: Some("生产就绪".to_string()),
                        onback: Some(EventHandler::new(move |_| last_event.set("PageHeader onback".to_string()))),
                        actions: rsx! { button { class: "btn-primary", r#type: "button", "新建同步任务" } },
                    }
                }
                article { class: "card extended-demo",
                    h2 { "formfield" }
                    FormField { label: "项目名称".to_string(), help: Some("可选说明".to_string()), error: None, required: Some(true),
                        input { class: "field-input", value: "{text}", placeholder: "输入名称", oninput: move |evt| text.set(evt.value()) }
                    }
                }
                article { class: "card extended-demo",
                    h2 { "combobox" }
                    Combobox { value: segmented(), options: platforms.clone(), open: open_dropdown(), placeholder: Some("搜索或选择平台".to_string()), onchange: move |value| segmented.set(value), ontoggle: move |value| open_dropdown.set(value), oninput: move |value| segmented.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "kbd" }
                    Kbd { keys: vec!["⌘".to_string(), "K".to_string()], aria_label: Some("Cmd K".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "result" }
                    ResultView { title: "构建完成".to_string(), description: Some("Desktop + Mobile + Web 全部通过。".to_string()), status: Some("success".to_string()), actions: rsx! { button { class: "btn-outline", r#type: "button", "查看产物" } } }
                }
                article { class: "card extended-demo",
                    h2 { "otpinput" }
                    OtpInput { value: otp_value(), length: Some(6), disabled: Some(false), onchange: move |value| otp_value.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "passwordstrength" }
                    input { class: "field-input", r#type: "password", value: "{password_value}", placeholder: "输入密码查看强度", oninput: move |evt| password_value.set(evt.value()) }
                    PasswordStrength { value: password_value(), min_length: Some(8) }
                }
                article { class: "card extended-demo",
                    h2 { "taginput" }
                    TagInput {
                        tags: tags(),
                        value: tag_input(),
                        placeholder: Some("输入标签按回车...".to_string()),
                        oninput: move |value| tag_input.set(value),
                        onadd: move |value: String| { let trimmed = value.trim().to_string(); if !trimmed.is_empty() { tags.push(trimmed); tag_input.set(String::new()); } },
                        onremove: move |value: String| { let rendered_tags = tags(); let next = rendered_tags.into_iter().filter(|tag| *tag != value).collect::<Vec<_>>(); tags.set(next); },
                    }
                }
                article { class: "card extended-demo",
                    h2 { "rating" }
                    Rating { value: rating(), max: Some(5), aria_label: Some("组件质量评分".to_string()), onchange: move |value| rating.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "calendar" }
                    Calendar { value: calendar_value(), month: Some(calendar_month()), onchange: move |value| calendar_value.set(value), onmonthchange: Some(EventHandler::new(move |value| calendar_month.set(value))) }
                }
                article { class: "card extended-demo",
                    h2 { "daterangepicker" }
                    DateRangePicker { start: range_start(), end: range_end(), onstart: move |value| range_start.set(value), onend: move |value| range_end.set(value), label_start: Some("开始".to_string()), label_end: Some("结束".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "timepicker" }
                    TimePicker { label: "开始时间".to_string(), value: time_value(), onchange: move |value| time_value.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "stepperinput" }
                    StepperInput { label: "并发任务数".to_string(), value: stepper_value(), min: Some(0), max: Some(32), step: Some(1), onchange: move |value| stepper_value.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "divider" }
                    Divider { label: Some("分区".to_string()), vertical: Some(false) }
                }
                article { class: "card extended-demo",
                    h2 { "list" }
                    List { items: vec!["Dioxus".to_string(), "Axum".to_string(), "SQLite".to_string()], title: Some("技术栈".to_string()), ordered: Some(true) }
                }
                article { class: "card extended-demo",
                    h2 { "descriptions" }
                    Descriptions { items: vec![("平台".to_string(), "Desktop + Mobile + Web".to_string()), ("状态".to_string(), "Ready".to_string())], title: Some("项目信息".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "keyvalue" }
                    KeyValue { items: vec![("Rust".to_string(), "1.85+".to_string()), ("Dioxus".to_string(), "0.7".to_string())], title: Some("版本".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "statcard" }
                    StatCard { label: "WASM Gzip".to_string(), value: "1.42 MB".to_string(), note: Some("release".to_string()), trend: Some("-8%".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "statistictrend" }
                    StatisticTrend { label: "构建耗时".to_string(), value: "14.2s".to_string(), delta: "12%".to_string(), direction: Some("down".to_string()), note: Some("本周".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "sparkline" }
                    Sparkline { values: vec![4.0, 6.0, 5.0, 8.0, 7.0, 11.0, 10.0], width: Some(120.0), height: Some(32.0), aria_label: Some("构建耗时趋势".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "timeline" }
                    Timeline { items: vec!["设计对齐".to_string(), "组件实现".to_string(), "测试验证".to_string()], title: Some("交付步骤".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "splitpane" }
                    SplitPane { title: Some("Split Pane".to_string()), orientation: Some("horizontal".to_string()), left: rsx! { p { "左侧预览" } }, right: rsx! { pre { class: "code-block", "右侧源码" } } }
                }
                article { class: "card extended-demo",
                    h2 { "carousel" }
                    Carousel { items: vec!["Desktop".to_string(), "Mobile".to_string(), "Web".to_string()], active: carousel(), onchange: move |value| carousel.set(value), aria_label: Some("平台轮播".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "banner" }
                    if banner_visible() { Banner { title: Some("发布提示".to_string()), message: "Dioxus Fullstack Suite 已更新。".to_string(), status: Some("success".to_string()), onclose: Some(EventHandler::new(move |_| banner_visible.set(false))), actions: rsx! { button { class: "btn-outline", r#type: "button", "查看" } } } }
                }
                article { class: "card extended-demo",
                    h2 { "notificationcenter" }
                    NotificationCenter { items: notification_items(), unread_count: Some(2), open: notifications_open(), ontoggle: move |value| notifications_open.set(value), onclear: Some(EventHandler::new(move |_| notification_items.set(Vec::new()))) }
                }
                article { class: "card extended-demo",
                    h2 { "sidebar" }
                    Sidebar { items: vec!["工作台".to_string(), "组件".to_string(), "模板".to_string()], active: nav_active(), title: Some("Sidebar".to_string()), onchange: move |value| nav_active.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "navbar" }
                    Navbar { brand: "one".to_string(), items: vec!["工作台".to_string(), "组件".to_string(), "模板".to_string()], active: nav_active(), onchange: move |value| nav_active.set(value), actions: rsx! { button { class: "btn-primary", r#type: "button", "新建" } } }
                }
                article { class: "card extended-demo",
                    h2 { "bottomnav" }
                    BottomNav { items: vec!["首页".to_string(), "组件".to_string(), "设置".to_string()], active: nav_active(), onchange: move |value| nav_active.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "anchor" }
                    Anchor { items: vec![("架构".to_string(), "#architecture".to_string()), ("组件".to_string(), "#components".to_string()), ("验证".to_string(), "#verification".to_string())], active: Some("#components".to_string()), aria_label: Some("页面目录".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "appshell" }
                    AppShell { sidebar: rsx! { p { class: "kpi-note", "Sidebar" } }, header: rsx! { strong { "AppShell" } }, footer: Some(rsx! { span { class: "kpi-note", "Footer" } }), p { class: "kpi-note", "Content slot" } }
                }
                article { class: "card extended-demo",
                    h2 { "backtop" }
                    BackTop { label: Some("返回顶部".to_string()), onclick: move |_| last_event.set("BackTop onclick".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "filterbar" }
                    FilterBar { filters: vec!["全部".to_string(), "已发布".to_string(), "草稿".to_string()], active: filter_active(), query: filter_query(), onchange: move |value| filter_active.set(value), oninput: move |value| filter_query.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "quickfilterpills" }
                    QuickFilterPills { items: vec!["全部".to_string(), "今天".to_string(), "本周".to_string(), "本月".to_string()], active: filter_active(), onchange: move |value| filter_active.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "terminal" }
                    Terminal { title: Some("dx serve".to_string()), lines: vec!["Compiled app_shell".to_string(), "Compiled ui_components".to_string(), "Client build completed successfully!".to_string()] }
                }
                article { class: "card extended-demo",
                    h2 { "logstream" }
                    LogStream { title: "构建日志".to_string(), lines: vec!["INFO Compiled service_mesh".to_string(), "INFO Bundling app...".to_string(), "INFO Running wasm-bindgen...".to_string()] }
                }
                article { class: "card extended-demo",
                    h2 { "chatbubble" }
                    ChatBubble { message: "帮我生成全栈 Dioxus 工程。".to_string(), role: Some("user".to_string()), author: Some("User".to_string()) }
                    ChatBubble { message: "已生成工程并运行检查。".to_string(), role: Some("assistant".to_string()), author: Some("one".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "avatargroup" }
                    AvatarGroup { names: vec!["Alice".to_string(), "Bob".to_string(), "Carol".to_string(), "Dan".to_string(), "Eve".to_string(), "Frank".to_string()], max: Some(4) }
                }
                article { class: "card extended-demo",
                    h2 { "metricring" }
                    MetricRing { value: 72, max: Some(100), label: "构建成功率".to_string() }
                }
                article { class: "card extended-demo",
                    h2 { "syncstatus" }
                    SyncStatus { label: "SQLite WAL".to_string(), status: Some("synced".to_string()), detail: Some("2 条已同步".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "releasenotes" }
                    ReleaseNotes { version: "v0.7.0".to_string(), title: "组件库更新".to_string(), items: vec!["新增 30+ 组件".to_string(), "响应式与可达性补齐".to_string(), "E2E 全部通过".to_string()] }
                }
                article { class: "card extended-demo",
                    h2 { "popover" }
                    Popover { label: "显示 Popover".to_string(), open: popover_open(), ontoggle: move |value| popover_open.set(value), p { "Popover content" } }
                }
                article { class: "card extended-demo",
                    h2 { "actionsheet" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| action_sheet_open.set(true), "打开 ActionSheet" }
                    ActionSheet { title: "订单操作".to_string(), items: vec!["立即同步至云端".to_string(), "丢弃本地草稿".to_string()], open: action_sheet_open(), onchoose: move |value| last_event.set(format!("ActionSheet onchoose: {value}")), ontoggle: move |value| action_sheet_open.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "floatingactionbutton" }
                    FloatingActionButton { label: "新建".to_string(), icon: Some("add".to_string()), onclick: move |_| last_event.set("FloatingActionButton onclick".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "floatingtoolbar" }
                    FloatingToolbar { title: "工具栏".to_string(), items: vec!["copy".to_string(), "sync".to_string(), "build".to_string()], onchoose: move |value| last_event.set(format!("FloatingToolbar onchoose: {value}")) }
                }
                article { class: "card extended-demo",
                    h2 { "splitbutton" }
                    SplitButton { label: "生成工程".to_string(), menu_items: vec!["Web".to_string(), "Desktop".to_string(), "Mobile".to_string()], open: split_open(), onclick: move |_| last_event.set("SplitButton onclick".to_string()), ontoggle: move |value| split_open.set(value), onchoose: move |value| last_event.set(format!("SplitButton onchoose: {value}")) }
                }
                article { class: "card extended-demo",
                    h2 { "shortcutbar" }
                    ShortcutBar { items: vec![("⌘+K".to_string(), "命令面板".to_string()), ("⌘+S".to_string(), "保存".to_string())], aria_label: Some("快捷键".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "promptinput" }
                    PromptInput { value: prompt_value(), placeholder: Some("输入指令…".to_string()), pending: false, oninput: move |value| prompt_value.set(value), onsubmit: move |value| { last_event.set(format!("PromptInput onsubmit: {value}")); prompt_value.set(String::new()); } }
                }
                article { class: "card extended-demo",
                    h2 { "countdown" }
                    Countdown { remaining_seconds: 90_061, label: Some("发布倒计时".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "affix" }
                    Affix { sticky: Some(true), offset: Some("12px".to_string()), p { class: "kpi-note", "Sticky toolbar" } }
                }
                article { class: "card extended-demo",
                    h2 { "emptypermission" }
                    EmptyPermission { title: Some("暂无权限".to_string()), description: Some("请联系管理员授权。".to_string()), action_label: Some("申请权限".to_string()), onclick: Some(EventHandler::new(move |_| last_event.set("EmptyPermission onclick".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "verificationbadge" }
                    VerificationBadge { label: "已验证".to_string(), status: Some("verified".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "pricingcard" }
                    PricingCard { title: "Pro".to_string(), price: "¥99".to_string(), period: Some("/ month".to_string()), description: Some("完整组件库 + 优先支持".to_string()), features: vec!["120 components".to_string(), "Themes".to_string(), "Support".to_string()], cta_label: Some("升级".to_string()), featured: Some(true), onclick: Some(EventHandler::new(move |_| last_event.set("PricingCard onclick".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "watermark" }
                    Watermark { text: "DRAFT".to_string(), p { class: "kpi-note", "Watermark content" } }
                }
                article { class: "card extended-demo",
                    h2 { "imagepreview" }
                    ImagePreview { src: "https://picsum.photos/240".to_string(), alt: "示例图片".to_string(), open: image_preview_open(), ontoggle: move |value| image_preview_open.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "deviceframeswitcher" }
                    DeviceFrameSwitcher { frames: vec!["Desktop".to_string(), "Tablet".to_string(), "Mobile".to_string()], active: device_frame(), onchange: move |value| device_frame.set(value), aria_label: Some("设备框架".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "diffviewer" }
                    DiffViewer { filename: Some("src/main.rs".to_string()), old: "fn main() {\n    println!(\"old\");\n}".to_string(), new: "fn main() {\n    println!(\"new\");\n}".to_string() }
                }
                article { class: "card extended-demo",
                    h2 { "colorpicker" }
                    ColorPicker { label: "主题色".to_string(), value: color_value(), onchange: move |value| color_value.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "audioplayer" }
                    AudioPlayer { src: "https://example.com/audio.mp3".to_string(), label: Some("音频预览".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "videoplayer" }
                    VideoPlayer { src: "https://example.com/video.mp4".to_string(), title: Some("视频预览".to_string()), poster: None }
                }
                article { class: "card extended-demo",
                    h2 { "masonry" }
                    Masonry { items: vec!["短内容".to_string(), "较长内容\n包含多行".to_string(), "Card".to_string(), "More".to_string()], columns: Some(2) }
                }
                article { class: "card extended-demo",
                    h2 { "kanban" }
                    Kanban { title: Some("Kanban".to_string()), columns: vec![("待处理".to_string(), vec!["设计".to_string(), "实现".to_string()]), ("进行中".to_string(), vec!["测试".to_string()]), ("完成".to_string(), vec![])] }
                }
                article { class: "card extended-demo",
                    h2 { "treeview" }
                    TreeView { items: vec![TreeNode::new("crates", vec![TreeNode::new("app-shell", vec![]), TreeNode::new("ui-components", vec![])]), TreeNode::new("apps", vec![TreeNode::new("web-client", vec![])])], active: Some("ui-components".to_string()), onchange: move |value| last_event.set(format!("TreeView onchange: {value}")), aria_label: Some("项目树".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "heatmap" }
                    Heatmap { values: vec![0,1,2,3,4,8,12,4,3,2,1,0,5,7,9,4], columns: Some(4), max: None, label: Some("构建热力图".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "transfer" }
                    Transfer { left: transfer_left(), right: transfer_right(), aria_label: Some("穿梭框".to_string()),
                        onmove_right: move |value: String| { let mut left = transfer_left(); left.retain(|item| *item != value); transfer_left.set(left); let mut right = transfer_right(); if !right.contains(&value) { right.push(value); } transfer_right.set(right); },
                        onmove_left: move |value: String| { let mut right = transfer_right(); right.retain(|item| *item != value); transfer_right.set(right); let mut left = transfer_left(); if !left.contains(&value) { left.push(value); } transfer_left.set(left); },
                    }
                }
                article { class: "card extended-demo",
                    h2 { "creditcardinput" }
                    CreditCardInput { label: "卡号".to_string(), value: credit_card(), onchange: move |value| credit_card.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "cronpicker" }
                    CronPicker { value: cron_value(), onchange: move |value| cron_value.set(value), aria_label: Some("Cron".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "enveditor" }
                    EnvEditor { items: env_items(), onchange: move |value| env_items.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "jsonviewer" }
                    JsonViewer { title: Some("package".to_string()), value: "{\n  \"name\": \"one\",\n  \"version\": \"0.7.0\"\n}".to_string(), max_height: Some("180px".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "markdownpreview" }
                    MarkdownPreview { title: Some("Markdown".to_string()), value: "# 标题\n\n- item\n\n```\ncode\n```".to_string() }
                }
                article { class: "card extended-demo",
                    h2 { "permissionmatrix" }
                    PermissionMatrix { roles: vec!["admin".to_string(), "editor".to_string(), "viewer".to_string()], permissions: vec!["users".to_string(), "content".to_string()], grants: permission_grants(), ontoggle: move |key| { let mut current = permission_grants(); if current.contains(&key) { current.retain(|item| *item != key); } else { current.push(key); } permission_grants.set(current); }, aria_label: Some("权限矩阵".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "pulltorefresh" }
                    PullToRefresh { refreshing: pull_refreshing(), onrefresh: move |_| { pull_refreshing.set(true); last_event.set("PullToRefresh onrefresh".to_string()); pull_refreshing.set(false); }, p { class: "kpi-note", "Pull refresh content" } }
                }
                article { class: "card extended-demo",
                    h2 { "swipeaction" }
                    SwipeAction { content: "左滑/点击查看操作".to_string(), actions: vec!["归档".to_string(), "删除".to_string()], open: swipe_open(), ontoggle: move |value| swipe_open.set(value), onchoose: move |value| last_event.set(format!("SwipeAction onchoose: {value}")) }
                }
                article { class: "card extended-demo",
                    h2 { "addresspicker" }
                    AddressPicker { value: address_value(), regions: vec!["西湖区".to_string(), "滨江区".to_string(), "余杭区".to_string()], onchange: move |value| address_value.set(value), label: Some("地址".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "cascadeselect" }
                    CascadeSelect { options: vec![("浙江".to_string(), vec!["杭州".to_string(), "宁波".to_string()]), ("江苏".to_string(), vec!["南京".to_string(), "苏州".to_string()])], value_primary: cascade_primary(), value_secondary: cascade_secondary(), onchange_primary: move |value| cascade_primary.set(value), onchange_secondary: move |value| cascade_secondary.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "cropper" }
                    Cropper { src: "https://picsum.photos/240".to_string(), alt: Some("裁剪".to_string()), value: crop_rect(), onchange: move |value| crop_rect.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "infinitescroll" }
                    InfiniteScroll { items: infinite_items(), loading: false, has_more: true, aria_label: Some("无限滚动".to_string()), onloadmore: move |_| { let len = infinite_items().len(); infinite_items.push(format!("Item {}", len + 1)); } }
                }
                article { class: "card extended-demo",
                    h2 { "mention" }
                    Mention { value: mention_value(), suggestions: vec!["alice".to_string(), "bob".to_string(), "carol".to_string()], open: mention_open(), oninput: move |value| mention_value.set(value), onchoose: move |name| { let current = mention_value(); let next = if let Some(index) = current.rfind('@') { format!("{}{} ", &current[..index + 1], name) } else { format!("@{name} ") }; mention_value.set(next); }, ontoggle: move |value| mention_open.set(value) }
                }
                article { class: "card extended-demo",
                    h2 { "form controls variants" }
                    Checkbox { label: "Required checkbox".to_string(), checked: checked(), onchange: move |value| checked.set(value), id: Some("checkbox-required".to_string()), required: Some(true) }
                    Checkbox { label: "Disabled checkbox".to_string(), checked: checked(), onchange: move |_| {}, disabled: Some(true) }
                    Radio { label: "Disabled radio".to_string(), checked: checked(), name: "disabled-target".to_string(), onchange: move |_| {}, disabled: Some(true) }
                    Toggle { label: "With description".to_string(), checked: checked(), onchange: move |value| checked.set(value), description: Some("补充说明".to_string()), id: Some("toggle-description".to_string()) }
                    Toggle { label: "Disabled toggle".to_string(), checked: checked(), onchange: move |_| {}, disabled: Some(true) }
                    Select { label: "Required select".to_string(), value: selected(), options: platforms.clone(), onchange: move |value| selected.set(value), id: Some("select-required".to_string()), required: Some(true) }
                    Select { label: "Disabled select".to_string(), value: selected(), options: platforms.clone(), onchange: move |_| {}, disabled: Some(true) }
                    Select { label: "Readonly select".to_string(), value: selected(), options: platforms.clone(), onchange: move |value: String| last_event.set(format!("Select Readonly onchange: {value}")), readonly: Some(true), id: Some("select-readonly".to_string()) }
                    Select { label: "Multiple select".to_string(), value: selected_multi(), options: platforms.clone(), onchange: move |value: String| { selected_multi.set(value.clone()); last_event.set(format!("Select Multiple onchange: {value}")); }, multiple: Some(true), id: Some("select-multiple".to_string()) }
                    Select { label: "Error select".to_string(), value: selected(), options: platforms.clone(), onchange: move |value| selected.set(value), id: Some("select-error".to_string()), error: Some("请选择有效选项".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "richtexteditor" }
                    RichTextEditor { value: rich_text(), onchange: move |value| rich_text.set(value), placeholder: Some("输入富文本…".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "signature" }
                    Signature { label: Some("签名".to_string()), onclear: Some(EventHandler::new(move |_| last_event.set("Signature onclear".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "tour" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| { tour_open.set(true); tour_step.set(0); }, "开始 Tour" }
                    Tour { steps: vec!["选择组件".to_string(), "调整 props".to_string(), "运行 E2E".to_string()], current: tour_step(), open: tour_open(), onchange: move |value| tour_step.set(value), ontoggle: move |value| tour_open.set(value), onfinish: Some(EventHandler::new(move |_| last_event.set("Tour onfinish".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "virtuallist" }
                    VirtualList { items: (1..=1000).map(|n| format!("Virtual item {n}")).collect::<Vec<_>>(), item_height: Some(32), height: Some(192), scroll_top: Some(320), aria_label: Some("虚拟列表".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "qrcode" }
                    QrCode { value: "https://stitch.google.com/projects/18095159954696214475".to_string(), size: Some(160), aria_label: Some("项目 QR Code".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "card variants" }
                    Card { title: "Card Elevated".to_string(), variant: Some("elevated".to_string()), subtitle: Some("默认卡片".to_string()), p { class: "kpi-note", "children slot" } }
                    Card { title: "Card Action".to_string(), variant: Some("action".to_string()), subtitle: Some("带操作".to_string()), actions: rsx! { button { class: "btn-primary", r#type: "button", "使用模板" } }, p { class: "kpi-note", "action footer" } }
                    Card { title: "Card Interactive".to_string(), variant: Some("interactive".to_string()), subtitle: Some("可点击".to_string()), onclick: Some(EventHandler::new(move |_| last_event.set("Card interactive onclick".to_string()))), p { class: "kpi-note", "点击卡片触发回调" } }
                }
                article { class: "card extended-demo",
                    h2 { "alert variants" }
                    Alert { title: Some("Info".to_string()), message: "信息提示".to_string(), variant: Some("info".to_string()) }
                    Alert { title: Some("Success".to_string()), message: "全端构建通过。".to_string(), variant: Some("success".to_string()) }
                    Alert { title: Some("Warning".to_string()), message: "未配置生产数据库。".to_string(), variant: Some("warning".to_string()), actions: Some(rsx! { button { class: "btn-outline", r#type: "button", onclick: move |_| last_event.set("Alert action".to_string()), "配置" } }) }
                    Alert { title: Some("Error".to_string()), message: "编译失败。".to_string(), variant: Some("error".to_string()), onclose: Some(EventHandler::new(move |_| last_event.set("Alert onclose".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "badge variants" }
                    Badge { label: "Badge".to_string(), variant: Some("numeric".to_string()), count: Some(4) }
                    Badge { label: "Status".to_string(), variant: Some("status".to_string()) }
                    Badge { label: "Success".to_string(), variant: Some("success".to_string()) }
                    Badge { label: "Dot".to_string(), variant: Some("dot".to_string()), dot: Some(true) }
                }
                article { class: "card extended-demo",
                    h2 { "toast variants" }
                    Toast { title: Some("Success".to_string()), message: "已保存。".to_string(), variant: Some("success".to_string()) }
                    Toast { title: Some("Default".to_string()), message: "已复制。".to_string(), variant: Some("default".to_string()), actions: Some(rsx! { button { class: "btn-ghost", r#type: "button", onclick: move |_| last_event.set("Toast action".to_string()), "撤销" } }) }
                    Toast { title: Some("Error".to_string()), message: "保存失败。".to_string(), variant: Some("error".to_string()), onclose: Some(EventHandler::new(move |_| last_event.set("Toast onclose".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "input variants" }
                    Input { label: "Text".to_string(), value: text(), placeholder: "输入".to_string(), oninput: move |value| text.set(value), id: Some("stitch-input-text".to_string()) }
                    Input { label: "Error".to_string(), value: text(), placeholder: "输入".to_string(), oninput: move |value| text.set(value), error: Some("此字段必填".to_string()), id: Some("stitch-input-error".to_string()) }
                    Input { label: "Icon".to_string(), value: text(), placeholder: "搜索".to_string(), oninput: move |value| text.set(value), icon: Some("search".to_string()) }
                    Input { label: "Disabled".to_string(), value: "disabled".to_string(), placeholder: "".to_string(), oninput: move |_| {}, disabled: Some(true) }
                    Input { label: "Readonly".to_string(), value: "readonly".to_string(), placeholder: "".to_string(), oninput: move |_| {}, readonly: Some(true) }
                }
                article { class: "card extended-demo",
                    h2 { "table standard variants" }
                    Table {
                        headers: vec!["平台".to_string(), "状态".to_string()],
                        rows: vec![vec!["Desktop".to_string(), "ok".to_string()]],
                        caption: Some("标准表格".to_string()),
                        empty_message: Some("暂无数据".to_string()),
                        variant: Some("standard".to_string()),
                        id: Some("table-standard-demo".to_string()),
                    }
                    Table {
                        headers: vec!["平台".to_string(), "状态".to_string()],
                        rows: vec![
                            vec!["Desktop".to_string(), "ok".to_string()],
                            vec!["Web".to_string(), "ok".to_string()],
                        ],
                        caption: Some("紧凑表格".to_string()),
                        empty_message: Some("暂无数据".to_string()),
                        variant: Some("standard".to_string()),
                        density: Some("compact".to_string()),
                        component_id: Some("table-compact".to_string()),
                        id: Some("table-compact-demo".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "table empty state" }
                    Table {
                        headers: vec!["服务".to_string(), "状态".to_string()],
                        rows: vec![],
                        caption: Some("空状态表格".to_string()),
                        empty_message: Some("暂无数据".to_string()),
                        variant: Some("standard".to_string()),
                        id: Some("table-empty-demo".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "table pagination linkage" }
                    Table {
                        headers: vec!["平台".to_string(), "状态".to_string()],
                        rows: table_paged_rows.clone(),
                        caption: Some("分页联动表格".to_string()),
                        empty_message: Some("暂无数据".to_string()),
                        variant: Some("standard".to_string()),
                        component_id: Some("table-paged".to_string()),
                        id: Some("table-paged-demo".to_string()),
                    }
                    Pagination {
                        page: table_page(),
                        total: table_total_pages,
                        onchange: move |value| { table_page.set(value); last_event.set(format!("Table Pagination onchange: {value}")); },
                        page_size: Some(table_page_size),
                        total_items: Some(4),
                        component_id: Some("pagination-table".to_string()),
                        class: Some("playground-pagination".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "accordion group variants" }
                    Accordion {
                        title: "Accordion Group".to_string(),
                        open: open_accordion_group(),
                        ontoggle: move |value| open_accordion_group.set(value),
                        id: Some("accordion-group-demo".to_string()),
                        variant: Some("group".to_string()),
                        p { "组内展开内容" }
                    }
                }
                article { class: "card extended-demo",
                    h2 { "slider error variants" }
                    Slider {
                        label: "风险阈值".to_string(),
                        value: slider_error_value(),
                        min: Some("0".to_string()),
                        max: Some("100".to_string()),
                        oninput: move |value: String| { slider_error_value.set(value.clone()); last_event.set(format!("Slider Error oninput: {value}")); },
                        id: Some("slider-error-demo".to_string()),
                        error: Some("阈值过低，请提高到 20 以上".to_string()),
                        show_value: Some(true),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "slider disabled variants" }
                    Slider {
                        label: "锁定阈值".to_string(),
                        value: slider_disabled_value(),
                        min: Some("0".to_string()),
                        max: Some("100".to_string()),
                        oninput: move |value: String| { slider_disabled_value.set(value.clone()); last_event.set(format!("Slider Disabled oninput: {value}")); },
                        id: Some("slider-disabled-demo".to_string()),
                        disabled: Some(true),
                        show_value: Some(true),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "datepicker error variants" }
                    DatePicker {
                        label: "Error date".to_string(),
                        value: date_error_value(),
                        onchange: move |value: String| { date_error_value.set(value.clone()); last_event.set(format!("DatePicker Error onchange: {value}")); },
                        id: Some("date-picker-error-demo".to_string()),
                        error: Some("日期超出可选范围".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "datepicker disabled variants" }
                    DatePicker {
                        label: "Disabled date".to_string(),
                        value: date_disabled_value(),
                        onchange: move |value: String| { date_disabled_value.set(value.clone()); last_event.set(format!("DatePicker Disabled onchange: {value}")); },
                        id: Some("date-picker-disabled-demo".to_string()),
                        disabled: Some(true),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "fileupload default variants" }
                    FileUpload { label: "Default upload".to_string(), accept: Some(".png,.json".to_string()), multiple: Some(false), onchange: move |value| last_event.set(format!("FileUpload Default onchange: {value}")), id: Some("file-upload-default-demo".to_string()), description: Some("请选择单个文件".to_string()), error: None }
                }
                article { class: "card extended-demo",
                    h2 { "fileupload error variants" }
                    FileUpload { label: "Error upload".to_string(), accept: Some(".png,.json".to_string()), multiple: Some(false), onchange: move |value| last_event.set(format!("FileUpload Error onchange: {value}")), id: Some("file-upload-error-demo".to_string()), error: Some("文件类型不支持".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "checkbox standard variants" }
                    Checkbox { label: "Standard unchecked".to_string(), checked: checked_standard(), onchange: move |value| { checked_standard.set(value); last_event.set(format!("Checkbox Standard onchange: {value}")); }, id: Some("checkbox-standard-demo".to_string()) }
                }
                article { class: "card extended-demo",
                    h2 { "splitpane vertical variants" }
                    SplitPane { title: Some("Split Pane Vertical".to_string()), orientation: Some("vertical".to_string()), left: rsx! { p { "Vertical left" } }, right: rsx! { pre { class: "code-block", "Vertical right" } } }
                }
                article { class: "card extended-demo",
                    h2 { "affix static variants" }
                    Affix { sticky: Some(false), offset: Some("12px".to_string()), p { class: "kpi-note", "Static toolbar" } }
                }
                article { class: "card extended-demo",
                    h2 { "pricingcard default variants" }
                    PricingCard { title: "Basic".to_string(), price: "¥0".to_string(), period: Some("/ month".to_string()), description: Some("基础组件库".to_string()), features: vec!["Basic widgets".to_string()], cta_label: Some("开始使用".to_string()), featured: Some(false), onclick: Some(EventHandler::new(move |_| last_event.set("PricingCard Basic onclick".to_string()))) }
                }
                article { class: "card extended-demo",
                    h2 { "infinitescroll loading variants" }
                    InfiniteScroll { items: vec!["Loading 1".to_string()], loading: true, has_more: true, aria_label: Some("无限滚动加载".to_string()), onloadmore: move |_| {} }
                }
                article { class: "card extended-demo",
                    h2 { "pulltorefresh loading variants" }
                    PullToRefresh { refreshing: pull_refreshing_held(), onrefresh: move |_| { pull_refreshing_held.set(true); last_event.set("PullToRefresh Held onrefresh".to_string()); }, p { class: "kpi-note", "Loading refresh content" } }
                }
                article { class: "card extended-demo",
                    h2 { "confirmdialog default variants" }
                    button { class: "btn-outline", r#type: "button", onclick: move |_| confirm_default_open.set(true), "打开默认 ConfirmDialog" }
                    ConfirmDialog {
                        title: "确认继续？".to_string(),
                        description: "此操作将继续执行。".to_string(),
                        confirm_label: "确认继续".to_string(),
                        cancel_label: Some("取消".to_string()),
                        open: confirm_default_open(),
                        destructive: Some(false),
                        ontoggle: move |value| confirm_default_open.set(value),
                        onconfirm: move |_| last_event.set("ConfirmDialog Default onconfirm".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "pagination dark-mobile variants" }
                    Pagination { variant: Some("dark-mobile".to_string()), page: page(), total: 8, onchange: move |value| { page.set(value); last_event.set(format!("Pagination onchange: {value}")); }, page_size: Some(10), total_items: Some(48), class: Some("playground-pagination".to_string()), max_visible: Some(4) }
                }
                article { class: "card extended-demo",
                    h2 { "timepicker error variants" }
                    TimePicker {
                        label: "Error time".to_string(),
                        value: time_error_value(),
                        onchange: move |value: String| { time_error_value.set(value.clone()); last_event.set(format!("TimePicker Error onchange: {value}")); },
                        id: Some("time-picker-error-demo".to_string()),
                        required: Some(true),
                        error: Some("时间格式无效或超出可选范围".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "timepicker disabled variants" }
                    TimePicker {
                        label: "Disabled time".to_string(),
                        value: time_disabled_value(),
                        onchange: move |value: String| { time_disabled_value.set(value.clone()); last_event.set(format!("TimePicker Disabled onchange: {value}")); },
                        id: Some("time-picker-disabled-demo".to_string()),
                        disabled: Some(true),
                        description: Some("时间窗口已锁定".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "accordion disabled variants" }
                    Accordion {
                        title: "Accordion Disabled".to_string(),
                        open: false,
                        ontoggle: move |value| last_event.set(format!("Accordion Disabled ontoggle: {value}")),
                        disabled: Some(true),
                        description: Some("禁用状态下不可展开".to_string()),
                        component_id: Some("accordion-disabled".to_string()),
                        p { "禁用插槽内容" }
                    }
                }
                article { class: "card extended-demo",
                    h2 { "tabs disabled variants" }
                    Tabs {
                        items: platforms.clone(),
                        active: active_tab(),
                        onchange: move |value: String| { active_tab.set(value.clone()); last_event.set(format!("Tabs Disabled onchange: {value}")); },
                        id: Some("tabs-disabled-demo".to_string()),
                        aria_label: Some("禁用标签页".to_string()),
                        disabled: Some(true),
                        component_id: Some("tabs-disabled".to_string()),
                    }
                }
                article { class: "card extended-demo",
                    h2 { "modal non-modal variants" }
                    Modal {
                        title: "Modal Non-modal".to_string(),
                        open: open_modal_non_modal(),
                        ontoggle: move |value| open_modal_non_modal.set(value),
                        non_modal: Some(true),
                        actions: Some(rsx! {
                            Button { label: "知道了".to_string(), onclick: move |_| open_modal_non_modal.set(false) }
                        }),
                        p { "非模态对话框内容" }
                    }
                }
                article { class: "card",
                    h2 { "基础状态组件" }
                    div { class: "primitive-demo",
                        p { class: "kpi-note", "Field / Notice / Spinner / Badges / BrandMark / DropdownMenu" }
                        Field { label: "Field（兼容）".to_string(), value: text(), placeholder: "输入".to_string(), oninput: move |value| text.set(value) }
                        Notice { message: "提示".to_string(), detail: "演练场状态正常".to_string(), is_error: false }
                        Spinner { label: "加载中".to_string() }
                        div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center;",
                            StatusBadge { status: ServiceStatus::Healthy }
                            TicketStatusBadge { status: TicketStatus::Open }
                            RoleBadge { role: Role::Admin }
                        }
                        BrandMark { brand: "one".to_string(), children: rsx! { span { class: "badge", "v1" } } }
                        DropdownMenu {
                            label: "更多操作".to_string(),
                            items: vec!["编辑".to_string(), "复制".to_string()],
                            open: open_dropdown_menu(),
                            ontoggle: move |value| open_dropdown_menu.set(value),
                            onchoose: move |value| { last_event.set(format!("DropdownMenu onchoose: {value}")); open_dropdown_menu.set(false); },
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn thirty_one_live_demos_are_listed() {
        // Keep this list in sync with `ComponentDocs` / Stitch `ALL_PRIMS`.
        let rendered = include_str!("playground.rs");
        let ids = [
            "button",
            "dropdown",
            "badge",
            "avatar",
            "input",
            "select",
            "checkbox",
            "radio",
            "toggle",
            "slider",
            "datepicker",
            "card",
            "table",
            "accordion",
            "tabs",
            "breadcrumb",
            "drawer",
            "modal",
            "tooltip",
            "toast",
            "alert",
            "loading",
            "skeleton",
            "commandpalette",
            "pagination",
            "codeblock",
            "emptystate",
            "textarea",
            "fileupload",
            "contextmenu",
            "serveraction",
        ];
        assert_eq!(ids.len(), 31);
        for id in ids {
            assert!(rendered.contains(id), "missing {id}");
        }
    }
}
