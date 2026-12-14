//! overlay 键盘交互测试: 通过 Dioxus VirtualDom 合成 keyboard 事件,
//! 直接驱动 overlay.rs 中 Tabs / Drawer / Modal / ConfirmDialog / CommandPalette 的
//! onkeydown 分支, 并用 Rc<RefCell<Vec<String>>> 记录回调参数断言。
//!
//! 事件分发辅助为本文件内最小实现: Collector 记录每个 ElementId 的属性与
//! keydown 监听器存在性; 找目标元素时优先按 id 属性, 找不到再按 keydown 监听器。

use dioxus::core::{
    AttributeValue, ElementId, Template, TemplateAttribute, TemplateNode, WriteMutations,
};
use dioxus::events::HasKeyboardData;
use dioxus::html::{
    Code, HtmlEventConverter, Key, Location, Modifiers, ModifiersInteraction, PlatformEventData,
};
use dioxus::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use ui_components::{CommandPalette, ConfirmDialog, Drawer, Modal, Tabs};

// ---- 最小键盘事件载体 ----------------------------------------------------

struct TestKeyboardData {
    key: Key,
}

impl HasKeyboardData for TestKeyboardData {
    fn key(&self) -> Key {
        stub_key(&self.key)
    }
    fn code(&self) -> Code {
        Code::Unidentified
    }
    fn location(&self) -> Location {
        Location::Standard
    }
    fn is_auto_repeating(&self) -> bool {
        false
    }
    fn is_composing(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl ModifiersInteraction for TestKeyboardData {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

fn key_event(key: Key) -> Rc<PlatformEventData> {
    Rc::new(PlatformEventData::new(Box::new(
        dioxus::html::KeyboardData::new(TestKeyboardData { key }),
    )))
}

include!("common/event_stubs.rs");

/// 最小事件转换器: 仅处理键盘事件(测试只分发 keydown), 其余返回零值惰性载体(见 event_stubs.rs)。
/// dioxus-html 的 onkeydown 监听器先收到 PlatformEventData, 再经此转换器
/// 转为 KeyboardData 后才调用组件回调; 不注册转换器会在转换时 unwrap panic。
struct TestKeyboardConverter;

struct TestFocusData;
impl dioxus::html::HasFocusData for TestFocusData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestMouseData;
impl dioxus::html::ModifiersInteraction for TestMouseData {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}
impl dioxus::html::InteractionLocation for TestMouseData {
    fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
        dioxus::html::geometry::ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
        dioxus::html::geometry::ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
        dioxus::html::geometry::PagePoint::new(0.0, 0.0)
    }
}
impl dioxus::html::InteractionElementOffset for TestMouseData {
    fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
        dioxus::html::geometry::ElementPoint::new(0.0, 0.0)
    }
    fn coordinates(&self) -> dioxus::html::geometry::Coordinates {
        dioxus::html::geometry::Coordinates::new(
            self.screen_coordinates(),
            self.client_coordinates(),
            self.element_coordinates(),
            self.page_coordinates(),
        )
    }
}
impl dioxus::html::PointerInteraction for TestMouseData {
    fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
        Some(dioxus::html::input_data::MouseButton::Primary)
    }
    fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
        dioxus::html::input_data::MouseButtonSet::new()
    }
}
impl dioxus::html::HasMouseData for TestMouseData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestFormData {
    value: String,
}
impl dioxus::html::HasFileData for TestFormData {
    fn files(&self) -> Vec<dioxus::html::FileData> {
        Vec::new()
    }
}
impl dioxus::events::HasFormData for TestFormData {
    fn value(&self) -> String {
        self.value.to_string()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, dioxus::html::FormValue)> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl HtmlEventConverter for TestKeyboardConverter {
    fn convert_keyboard_data(&self, event: &PlatformEventData) -> dioxus::html::KeyboardData {
        // KeyboardData 非 Clone: 从 PlatformEventData 里已携带的测试键盘数据
        // 读出 key, 重新构造一个等价的 KeyboardData 返回。
        let key = match event.downcast::<dioxus::html::KeyboardData>() {
            Some(source) => source.key(),
            None => stub_key(&Key::Unidentified),
        };
        dioxus::html::KeyboardData::new(TestKeyboardData { key })
    }
    fn convert_animation_data(&self, _event: &PlatformEventData) -> dioxus::html::AnimationData {
        dioxus::html::AnimationData::new(TestAnimationData)
    }
    fn convert_cancel_data(&self, _event: &PlatformEventData) -> dioxus::html::CancelData {
        dioxus::html::CancelData::new(TestCancelData)
    }
    fn convert_clipboard_data(&self, _event: &PlatformEventData) -> dioxus::html::ClipboardData {
        dioxus::html::ClipboardData::new(TestClipboardData)
    }
    fn convert_composition_data(
        &self,
        _event: &PlatformEventData,
    ) -> dioxus::html::CompositionData {
        dioxus::html::CompositionData::new(TestCompositionData)
    }
    fn convert_drag_data(&self, _event: &PlatformEventData) -> dioxus::html::DragData {
        dioxus::html::DragData::new(TestDragData)
    }
    fn convert_focus_data(&self, _event: &PlatformEventData) -> dioxus::html::FocusData {
        dioxus::html::FocusData::new(TestFocusData)
    }
    fn convert_form_data(&self, _event: &PlatformEventData) -> dioxus::html::FormData {
        dioxus::html::FormData::from(TestFormData {
            value: String::new(),
        })
    }
    fn convert_image_data(&self, _event: &PlatformEventData) -> dioxus::html::ImageData {
        dioxus::html::ImageData::new(TestImageData)
    }
    fn convert_media_data(&self, _event: &PlatformEventData) -> dioxus::html::MediaData {
        dioxus::html::MediaData::new(TestMediaData)
    }
    fn convert_mounted_data(&self, _event: &PlatformEventData) -> dioxus::html::MountedData {
        dioxus::html::MountedData::new(())
    }
    fn convert_mouse_data(&self, _event: &PlatformEventData) -> dioxus::html::MouseData {
        dioxus::html::MouseData::new(TestMouseData)
    }
    fn convert_pointer_data(&self, _event: &PlatformEventData) -> dioxus::html::PointerData {
        dioxus::html::PointerData::new(TestPointerData)
    }
    fn convert_resize_data(&self, _event: &PlatformEventData) -> dioxus::html::ResizeData {
        dioxus::html::ResizeData::new(TestResizeData)
    }
    fn convert_scroll_data(&self, _event: &PlatformEventData) -> dioxus::html::ScrollData {
        dioxus::html::ScrollData::new(TestScrollData)
    }
    fn convert_selection_data(&self, _event: &PlatformEventData) -> dioxus::html::SelectionData {
        dioxus::html::SelectionData::new(TestSelectionData)
    }
    fn convert_toggle_data(&self, _event: &PlatformEventData) -> dioxus::html::ToggleData {
        dioxus::html::ToggleData::new(TestToggleData)
    }
    fn convert_touch_data(&self, _event: &PlatformEventData) -> dioxus::html::TouchData {
        dioxus::html::TouchData::new(TestTouchData)
    }
    fn convert_transition_data(&self, _event: &PlatformEventData) -> dioxus::html::TransitionData {
        dioxus::html::TransitionData::new(TestTransitionData)
    }
    fn convert_visible_data(&self, _event: &PlatformEventData) -> dioxus::html::VisibleData {
        dioxus::html::VisibleData::new(TestVisibleData)
    }
    fn convert_wheel_data(&self, _event: &PlatformEventData) -> dioxus::html::WheelData {
        dioxus::html::WheelData::new(TestWheelData)
    }
}

// ---- Collector: 记录属性与 keydown 监听器 --------------------------------

#[derive(Default)]
struct Collector {
    /// element_id -> (attr_name -> value 文本形式)
    attrs: HashMap<usize, HashMap<String, String>>,
    /// 拥有 keydown 监听器的 element_id 集合
    keydown_ids: Vec<usize>,
}

fn attr_value_text(value: &AttributeValue) -> String {
    match value {
        AttributeValue::Text(text) => text.to_string(),
        AttributeValue::Float(number) => number.to_string(),
        AttributeValue::Int(number) => number.to_string(),
        AttributeValue::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn walk_nodes(nodes: &[TemplateNode], out: &mut Collector, id: ElementId) {
    for node in nodes {
        if let TemplateNode::Element {
            attrs, children, ..
        } = node
        {
            for attr in attrs.iter() {
                if let TemplateAttribute::Static { name, value, .. } = attr {
                    out.attrs
                        .entry(id.0)
                        .or_default()
                        .insert(name.to_string(), value.to_string());
                }
            }
            walk_nodes(children, out, id);
        }
    }
}

impl WriteMutations for Collector {
    fn append_children(&mut self, _id: ElementId, _m: usize) {}
    fn assign_node_id(&mut self, _path: &'static [u8], _id: ElementId) {}
    fn create_placeholder(&mut self, _id: ElementId) {}
    fn create_text_node(&mut self, _value: &str, _id: ElementId) {}
    fn load_template(&mut self, template: Template, index: usize, id: ElementId) {
        walk_nodes(&template.roots[index..index + 1], self, id);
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
        id: ElementId,
    ) {
        self.attrs
            .entry(id.0)
            .or_default()
            .insert(name.to_string(), attr_value_text(value));
    }
    fn set_node_text(&mut self, _value: &str, _id: ElementId) {}
    fn create_event_listener(&mut self, name: &'static str, id: ElementId) {
        if name == "keydown" {
            self.keydown_ids.push(id.0);
        }
    }
    fn remove_event_listener(&mut self, _name: &'static str, _id: ElementId) {}
    fn remove_node(&mut self, _id: ElementId) {}
    fn push_root(&mut self, _id: ElementId) {}
}

fn render(app: fn() -> Element) -> (VirtualDom, Collector) {
    let mut dom = VirtualDom::new(app);
    let mut collector = Collector::default();
    dom.rebuild(&mut collector);
    (dom, collector)
}

/// 按 id 属性找元素; 找不到返回 None(注意: 冒泡分发时找错元素只会漏触发目标监听器,
/// 断言会失败而非假通过)。
fn find_by_id_attr(collector: &Collector, id_attr: &str, value: &str) -> Option<ElementId> {
    collector
        .attrs
        .iter()
        .find(|(_, attrs)| attrs.get(id_attr).map(|v| v.as_str()) == Some(value))
        .map(|(id, _)| ElementId(*id))
}

fn find_tab_button(collector: &Collector, index: usize) -> ElementId {
    let wanted = format!("stitch-tabs-tab-{index}");
    match find_by_id_attr(collector, "id", &wanted) {
        Some(id) => id,
        None => {
            // 退化: 按 keydown 监听器出现顺序取第 index 个
            let found = collector.keydown_ids.get(index).copied();
            assert!(found.is_some(), "Tabs 应有 keydown 监听器");
            match found {
                Some(id) => ElementId(id),
                None => ElementId(0),
            }
        }
    }
}

fn dispatch_keydown(dom: &VirtualDom, target: ElementId, key: Key) {
    static CONVERTER_ONCE: std::sync::Once = std::sync::Once::new();
    CONVERTER_ONCE.call_once(|| {
        dioxus::html::set_event_converter(Box::new(TestKeyboardConverter));
    });
    #[allow(deprecated)]
    dom.handle_event("keydown", key_event(key), target, true);
}

// ---- 测试 App(用全局静态日志跨越多次 render 收集回调) -------------------
// 注: dioxus 组件的 EventHandler 需要 'static 闭包; 用 thread_local 存日志,
// 每个测试在 render 前清空。

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn push_log(entry: String) {
    LOG.with(|log| log.borrow_mut().push(entry));
}

fn take_log() -> Vec<String> {
    LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

fn clear_log() {
    LOG.with(|log| log.borrow_mut().clear());
}

// Tabs
fn app_tabs() -> Element {
    rsx! {
        Tabs {
            items: vec!["第一".to_string(), "第二".to_string(), "第三".to_string()],
            active: "第三".to_string(),
            onchange: move |value: String| push_log(format!("change:{value}")),
        }
    }
}

fn app_tabs_disabled() -> Element {
    rsx! {
        Tabs {
            items: vec!["第一".to_string(), "第二".to_string(), "第三".to_string()],
            active: "第一".to_string(),
            disabled: Some(true),
            onchange: move |value: String| push_log(format!("change:{value}")),
        }
    }
}

#[test]
fn tabs_arrow_right_wraps_from_last() {
    clear_log();
    let (mut dom, collector) = render(app_tabs);
    // active=第三(index 2), ArrowRight 应循环到 第一
    dispatch_keydown(&dom, find_tab_button(&collector, 2), Key::ArrowRight);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["change:第一".to_string()]);
}

#[test]
fn tabs_arrow_left_wraps_and_home_end() {
    clear_log();
    let (mut dom, collector) = render(app_tabs);
    // active=第三(index 2), ArrowLeft -> 第二
    dispatch_keydown(&dom, find_tab_button(&collector, 2), Key::ArrowLeft);
    // Home -> 第一, End -> 第三
    dispatch_keydown(&dom, find_tab_button(&collector, 0), Key::Home);
    dispatch_keydown(&dom, find_tab_button(&collector, 0), Key::End);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(
        take_log(),
        vec![
            "change:第二".to_string(),
            "change:第一".to_string(),
            "change:第三".to_string()
        ]
    );
}

#[test]
fn tabs_disabled_keydown_never_fires() {
    clear_log();
    let (mut dom, collector) = render(app_tabs_disabled);
    dispatch_keydown(&dom, find_tab_button(&collector, 0), Key::ArrowRight);
    dispatch_keydown(&dom, find_tab_button(&collector, 0), Key::ArrowLeft);
    dom.render_immediate(&mut Collector::default());
    assert!(take_log().is_empty(), "disabled 时键盘不应触发 onchange");
}

// Drawer / Modal / ConfirmDialog: Escape 关闭

fn app_drawer() -> Element {
    rsx! {
        Drawer { title: "抽屉".to_string(), open: true, ontoggle: move |v: bool| push_log(format!("toggle:{v}")), p { "抽屉内容" } }
    }
}

fn app_modal() -> Element {
    rsx! {
        Modal { title: "弹窗".to_string(), open: true, ontoggle: move |v: bool| push_log(format!("toggle:{v}")), p { "弹窗内容" } }
    }
}

fn app_confirm() -> Element {
    rsx! {
        ConfirmDialog {
            title: "确认删除".to_string(),
            description: "此操作不可恢复".to_string(),
            confirm_label: "删除".to_string(),
            open: true,
            ontoggle: move |v: bool| push_log(format!("toggle:{v}")),
            onconfirm: move |_evt: MouseEvent| push_log("confirm".to_string()),
        }
    }
}

/// 取拥有 keydown 监听器的元素(Escape 处理器挂在最外层 div 上;
/// 若组件内部还有其他 keydown 监听器, 取第一个 keydown 元素)。
fn first_keydown_target(collector: &Collector) -> ElementId {
    let found = collector.keydown_ids.first().copied();
    assert!(found.is_some(), "组件应注册 keydown 监听器");
    match found {
        Some(id) => ElementId(id),
        None => ElementId(0),
    }
}

#[test]
fn drawer_escape_closes() {
    clear_log();
    let (mut dom, collector) = render(app_drawer);
    dispatch_keydown(&dom, first_keydown_target(&collector), Key::Escape);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["toggle:false".to_string()]);
}

#[test]
fn modal_escape_closes() {
    clear_log();
    let (mut dom, collector) = render(app_modal);
    dispatch_keydown(&dom, first_keydown_target(&collector), Key::Escape);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["toggle:false".to_string()]);
}

#[test]
fn confirm_dialog_escape_closes_without_confirm() {
    clear_log();
    let (mut dom, collector) = render(app_confirm);
    dispatch_keydown(&dom, first_keydown_target(&collector), Key::Escape);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["toggle:false".to_string()]);
}

// CommandPalette: 上下移动边界 + Escape

fn app_palette() -> Element {
    rsx! {
        CommandPalette {
            query: String::new(),
            items: vec!["甲命令".to_string(), "乙命令".to_string(), "丙命令".to_string()],
            open: true,
            ontoggle: move |v: bool| push_log(format!("toggle:{v}")),
            onquery: move |v: String| push_log(format!("query:{v}")),
            onchoose: move |v: String| push_log(format!("choose:{v}")),
        }
    }
}

#[test]
fn command_palette_arrow_moves_clamped_and_escape() {
    clear_log();
    let (mut dom, mut collector) = render(app_palette);
    let target = first_keydown_target(&collector);

    // 下移两次到末项(丙), 第三次仍停在末项(边界钳制): aria-activedescendant 应钳在 option-2
    for _ in 0..3 {
        dispatch_keydown(&dom, target, Key::ArrowDown);
        dom.render_immediate(&mut collector);
    }
    assert!(
        collector
            .attrs
            .values()
            .any(|attrs| attrs.get("aria-activedescendant").map(|s| s.as_str())
                == Some("command-palette-option-2")),
        "连按 ArrowDown 后 aria-activedescendant 应钳制在 command-palette-option-2, 实际 attrs: {:?}",
        collector.attrs
    );

    // 上移回首项附近: 两次 ArrowUp -> 甲; 再 ArrowUp 仍停在甲(下界钳制)
    for _ in 0..3 {
        dispatch_keydown(&dom, target, Key::ArrowUp);
        dom.render_immediate(&mut collector);
    }
    assert!(
        collector.attrs.values().any(|attrs| attrs
            .get("aria-activedescendant")
            .map(|s| s.as_str())
            == Some("command-palette-option-0")),
        "连按 ArrowUp 后 aria-activedescendant 应钳制在 command-palette-option-0, 实际 attrs: {:?}",
        collector.attrs
    );

    // Escape 关闭
    dispatch_keydown(&dom, target, Key::Escape);
    dom.render_immediate(&mut collector);
    assert_eq!(take_log(), vec!["toggle:false".to_string()]);
}

#[test]
fn command_palette_enter_chooses_highlighted_after_arrows() {
    clear_log();
    let (mut dom, mut collector) = render(app_palette);
    let target = first_keydown_target(&collector);
    // 下移一次高亮从甲(0)到乙(1), Enter 应 choose:乙命令 并 toggle:false
    dispatch_keydown(&dom, target, Key::ArrowDown);
    dom.render_immediate(&mut collector);
    dispatch_keydown(&dom, target, Key::Enter);
    dom.render_immediate(&mut collector);
    assert_eq!(
        take_log(),
        vec!["choose:乙命令".to_string(), "toggle:false".to_string()]
    );
}

#[test]
fn command_palette_enter_without_move_chooses_first() {
    clear_log();
    let (mut dom, mut collector) = render(app_palette);
    let target = first_keydown_target(&collector);
    // 未移动时 current_active=0, Enter 直接选首项
    dispatch_keydown(&dom, target, Key::Enter);
    dom.render_immediate(&mut collector);
    assert_eq!(
        take_log(),
        vec!["choose:甲命令".to_string(), "toggle:false".to_string()]
    );
}

fn app_palette_empty() -> Element {
    rsx! {
        CommandPalette {
            query: String::new(),
            items: vec![],
            open: true,
            ontoggle: move |v: bool| push_log(format!("toggle:{v}")),
            onquery: move |v: String| push_log(format!("query:{v}")),
            onchoose: move |v: String| push_log(format!("choose:{v}")),
        }
    }
}

#[test]
fn command_palette_enter_on_empty_never_chooses() {
    clear_log();
    let (mut dom, mut collector) = render(app_palette_empty);
    let target = first_keydown_target(&collector);
    // 空列表: filtered.get(0) 为 None, Enter 分支不触发 choose/toggle
    dispatch_keydown(&dom, target, Key::Enter);
    dom.render_immediate(&mut collector);
    assert!(take_log().is_empty(), "空列表 Enter 不应触发 choose/toggle");
}

// ---- 不可测登记(事件面普查, 2026-12-14) --------------------------------
// 通读 src/stitch_primitives/{overlay,form,nav,data,feedback}.rs + lib.rs:
// - onmouseenter/onmouseleave/onmouseover/onmouseout/onblur: 无任一组件挂载
//   (Tooltip 仅 title 属性, 无监听器), 无分发目标, 登记不可测;
// - Combobox onfocus 是全仓唯一 onfocus(见 interactions.rs 新增测试);
// - onclick 已由 interactions.rs 覆盖(Pagination/TagInput/Signature/Cropper);
// - contextmenu(Overlay ContextMenu)需 Mouse 转换且 evt.prevent_default,
//   converter 的 mouse 路已在 interactions.rs 实现, 仅未找到键盘文件目标
//   故本文件不测(其 click 已覆盖路径可复用)。
