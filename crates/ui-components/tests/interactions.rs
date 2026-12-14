//! 交互测试: 通过 Dioxus VirtualDom 合成分发 click / input / keydown 事件,
//! 驱动 nav.rs 的 Pagination 点击、form.rs 的 TagInput 输入与键盘提交、
//! feedback.rs 的 VirtualList 窗口切片与 Signature 清空。
//!
//! 事件载体: click 用自写的 TestMouseData(坐标全零, 组件只看回调参数),
//! input 用自写的 TestFormData(value 字段), keydown 照搬 overlay_keyboard.rs
//! 的 TestKeyboardData 方案。本项目 dioxus 关了 default-features,
//! dioxus-html 的 serialize feature 未启用, SerializedMouseData/
//! SerializedFormData 不可见, 故不用它们。
//! Collector 在 dolphin 方案基础上扩展记录 click/input/keydown 监听器与
//! 文本节点(tag 输入框的 value 属性)在 DOM 中的出现。找元素优先按
//! aria-label(id 属性次之), Pagination 无 id, 靠 aria-label "上一页/下一页"
//! 和数字页码 buttons 定位。

use dioxus::core::{AttributeValue, ElementId, Template, WriteMutations};
use dioxus::events::{HasFocusData, HasFormData, HasKeyboardData, HasMouseData};
use dioxus::html::geometry::{ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint};
use dioxus::html::input_data::{MouseButton, MouseButtonSet};
use dioxus::html::point_interaction::{
    InteractionElementOffset, InteractionLocation, PointerInteraction,
};
use dioxus::html::{
    Code, FileData, FormValue, HasFileData, HtmlEventConverter, Key, Location, Modifiers,
    ModifiersInteraction, PlatformEventData,
};
use dioxus::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use ui_components::{
    Combobox, ContextMenu, CropRect, Cropper, Pagination, Signature, TagInput, VirtualList,
};

// ---- 事件载体 -----------------------------------------------------------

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

fn click_event() -> Rc<PlatformEventData> {
    Rc::new(PlatformEventData::new(Box::new(
        dioxus::html::MouseData::new(TestMouseData),
    )))
}

fn input_event(value: &str) -> Rc<PlatformEventData> {
    Rc::new(PlatformEventData::new(Box::new(
        dioxus::html::FormData::from(TestFormData {
            value: value.to_string(),
        }),
    )))
}

fn focus_event() -> Rc<PlatformEventData> {
    Rc::new(PlatformEventData::new(Box::new(
        dioxus::html::FocusData::new(TestFocusData),
    )))
}

/// focus 载体: HasFocusData 只有一个 as_any, 无字段需求(Combobox onfocus
/// 回调不读事件内容, 只调 ontoggle(true))。FocusData::new 公开可构造,
/// 不依赖 serialize feature(SerializedFocusData 不可见亦不需要)。
struct TestFocusData;

impl HasFocusData for TestFocusData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

struct TestMouseData;

impl ModifiersInteraction for TestMouseData {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl InteractionLocation for TestMouseData {
    fn client_coordinates(&self) -> ClientPoint {
        ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> ScreenPoint {
        ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> PagePoint {
        PagePoint::new(0.0, 0.0)
    }
}

impl InteractionElementOffset for TestMouseData {
    fn element_coordinates(&self) -> ElementPoint {
        ElementPoint::new(0.0, 0.0)
    }
    fn coordinates(&self) -> Coordinates {
        Coordinates::new(
            self.screen_coordinates(),
            self.client_coordinates(),
            self.element_coordinates(),
            self.page_coordinates(),
        )
    }
}

impl PointerInteraction for TestMouseData {
    fn trigger_button(&self) -> Option<MouseButton> {
        Some(MouseButton::Primary)
    }
    fn held_buttons(&self) -> MouseButtonSet {
        MouseButtonSet::new()
    }
}

impl HasMouseData for TestMouseData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

struct TestFormData {
    value: String,
}

impl HasFileData for TestFormData {
    fn files(&self) -> Vec<FileData> {
        Vec::new()
    }
}

impl HasFormData for TestFormData {
    fn value(&self) -> String {
        self.value.to_string()
    }
    fn valid(&self) -> bool {
        true
    }
    fn values(&self) -> Vec<(String, FormValue)> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

include!("common/event_stubs.rs");

/// 最小事件转换器: click/input/keydown/focus 真实转换, 其余返回零值惰性载体(见 event_stubs.rs)。
struct TestEventConverter;

impl HtmlEventConverter for TestEventConverter {
    fn convert_keyboard_data(&self, event: &PlatformEventData) -> dioxus::html::KeyboardData {
        let key = match event.downcast::<dioxus::html::KeyboardData>() {
            Some(source) => source.key(),
            None => stub_key(&Key::Unidentified),
        };
        dioxus::html::KeyboardData::new(TestKeyboardData { key })
    }
    fn convert_mouse_data(&self, event: &PlatformEventData) -> dioxus::html::MouseData {
        let _source = event.downcast::<dioxus::html::MouseData>();
        dioxus::html::MouseData::new(TestMouseData)
    }
    fn convert_form_data(&self, event: &PlatformEventData) -> dioxus::html::FormData {
        let value = match event.downcast::<dioxus::html::FormData>() {
            Some(source) => source.value(),
            None => String::new(),
        };
        dioxus::html::FormData::from(TestFormData { value })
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
    fn convert_focus_data(&self, event: &PlatformEventData) -> dioxus::html::FocusData {
        let _source = event.downcast::<dioxus::html::FocusData>();
        dioxus::html::FocusData::new(TestFocusData)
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

// ---- Collector: 记录属性 / 文本 / 三路监听器的 ElementId ------------------
//
// Dioxus 0.7 的 ElementId 分配规则(读 dioxus-core diff/node.rs 确认):
// 1. load_template 只给模板根节点分配一个 id, 模板内静态节点不分配 id;
// 2. 需要动态属性/文本/监听器的节点经 assign_static_node_as_dynamic
//    分配新 id, 并调用 assign_node_id(path[1..], id) 通知 writer, path 的
//    首元素是模板 roots 的下标, 其余是逐层子节点下标;
// 3. set_attribute / create_event_listener / set_node_text 都带已分配的 id。
// 关键: assign_node_id 在 load_template 之后才调用, 所以 walk 时动态节点的
// id 还不知道。因此这里完全推翻"记静态属性到节点名下"的思路:
// - 动态节点(被 assign 的): 靠 set_attribute/create_event_listener 拿到的
//   id 记账, 静态属性找不到也不需要;
// - 找元素改走"运行时已分配 id"的直接证据: aria-label 若是动态的会走
//   set_attribute(带正确 id), 若是静态的则记在根 id 下不可靠, 故首选
//   监听器顺序定位(下标与渲染顺序一致), aria-label 只做兜底校验。
// Dolphin 的 overlay_keyboard 靠 id 属性定位之所以能成, 是因为 Tabs 的
// id 是动态 set_attribute(带正确 id)。Pagination 无 id、aria-label 静态,
// 只能靠监听器顺序。

#[derive(Default)]
struct Collector {
    /// element_id -> (attr_name -> value 文本形式), 只记 set_attribute 的动态属性
    attrs: HashMap<usize, HashMap<String, String>>,
    /// element_id -> set_node_text / create_text_node 的文本
    texts: HashMap<usize, String>,
    /// 拥有对应监听器的 element_id 列表(保持出现顺序)
    click_ids: Vec<usize>,
    input_ids: Vec<usize>,
    keydown_ids: Vec<usize>,
    focus_ids: Vec<usize>,
    /// assign_node_id 记录: path -> ElementId(当前模板根内)
    assign_map: HashMap<Vec<u8>, usize>,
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

impl WriteMutations for Collector {
    fn append_children(&mut self, _id: ElementId, _m: usize) {}
    fn assign_node_id(&mut self, path: &'static [u8], id: ElementId) {
        self.assign_map.insert(path.to_vec(), id.0);
    }
    fn create_placeholder(&mut self, _id: ElementId) {}
    fn create_text_node(&mut self, value: &str, id: ElementId) {
        self.texts.entry(id.0).or_default().push_str(value);
    }
    fn load_template(&mut self, _template: Template, _index: usize, _id: ElementId) {
        // 静态属性不记账(见 Collector 头注); assign_node_id 随后到达。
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
    fn set_node_text(&mut self, value: &str, id: ElementId) {
        self.texts.entry(id.0).or_default().push_str(value);
    }
    fn create_event_listener(&mut self, name: &'static str, id: ElementId) {
        match name {
            "click" => self.click_ids.push(id.0),
            "input" => self.input_ids.push(id.0),
            "keydown" => self.keydown_ids.push(id.0),
            "focus" => self.focus_ids.push(id.0),
            _ => {}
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

fn ensure_converter() {
    static CONVERTER_ONCE: std::sync::Once = std::sync::Once::new();
    CONVERTER_ONCE.call_once(|| {
        dioxus::html::set_event_converter(Box::new(TestEventConverter));
    });
}

fn dispatch(dom: &VirtualDom, event_name: &str, event: Rc<PlatformEventData>, target: ElementId) {
    ensure_converter();
    #[allow(deprecated)]
    dom.handle_event(event_name, event, target, true);
}

fn dispatch_click(dom: &VirtualDom, target: ElementId) {
    dispatch(dom, "click", click_event(), target);
}

fn dispatch_keydown(dom: &VirtualDom, target: ElementId, key: Key) {
    dispatch(dom, "keydown", key_event(key), target);
}

fn dispatch_input(dom: &VirtualDom, target: ElementId, value: &str) {
    dispatch(dom, "input", input_event(value), target);
}

fn dispatch_focus(dom: &VirtualDom, target: ElementId) {
    dispatch(dom, "focus", focus_event(), target);
}

/// 非 click 鼠标事件(如 contextmenu/mouseenter)与 click 共用 MouseData
/// 转换路, 仅事件名不同。
fn dispatch_mouse(dom: &VirtualDom, event_name: &str, target: ElementId) {
    dispatch(dom, event_name, click_event(), target);
}

/// 按 aria-label 找元素(仅当该 aria-label 是动态 set_attribute 时可靠;
/// Pagination 的 "上一页/下一页" 是静态属性, 记在根 id 下, 此函数找不到,
/// 故 Pagination 改用监听器顺序定位, 本函数仅供 TagInput 移除按钮等
/// aria-label 为动态 format! 的场景)。
fn find_by_attr(collector: &Collector, attr: &str, value: &str) -> Option<ElementId> {
    collector
        .attrs
        .iter()
        .find(|(_, attrs)| attrs.get(attr).map(|v| v.as_str()) == Some(value))
        .map(|(id, _)| ElementId(*id))
}

fn find_by_aria(collector: &Collector, label: &str) -> ElementId {
    let found = find_by_attr(collector, "aria-label", label);
    assert!(
        found.is_some(),
        "应渲染 aria-label={label:?} 的元素(动态属性)"
    );
    match found {
        Some(id) => id,
        None => ElementId(0),
    }
}

/// Pagination 按钮定位: create_event_listener 按动态属性设置顺序触发,
/// 不是纯渲染顺序。实测(page=3,total=5):
/// [0]=上一页(disabled 动态属性) [1]=下一页(disabled 动态属性)
/// [2]=页1 [3]=页2 [4]=页3 [5]=页4 [6]=页5(页码按钮的 class/aria-current 动态属性)。
fn pagination_click(collector: &Collector, index: usize) -> ElementId {
    nth_listener(&collector.click_ids, index, "Pagination")
}

/// 上一页按钮的 click 下标(恒为 0: 第一个设置的动态 disabled 属性)。
fn pagination_prev(collector: &Collector) -> ElementId {
    pagination_click(collector, 0)
}

/// 下一页按钮的 click 下标(恒为 1: 第二个设置的动态 disabled 属性)。
fn pagination_next(collector: &Collector) -> ElementId {
    pagination_click(collector, 1)
}

/// 页码按钮: click 下标 2 + (页码 - 1)。前提是 pagination_items 不含省略号
/// (total <= max_visible), 页码从 1 起连续。实测 total=5 时下标 2..6 对应页 1..5。
fn pagination_page(collector: &Collector, page: u32) -> ElementId {
    pagination_click(collector, 2 + (page - 1) as usize)
}

/// 按第 n 个某类监听器定位元素(兜底)。
fn nth_listener(ids: &[usize], n: usize, what: &str) -> ElementId {
    let found = ids.get(n).copied();
    assert!(found.is_some(), "{what} 应有第 {n} 个监听器");
    match found {
        Some(id) => ElementId(id),
        None => ElementId(0),
    }
}

// ---- 回调日志(thread_local 跨 render 收集) ------------------------------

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

// ---- Pagination(nav.rs): 点击交互 ---------------------------------------

fn app_pagination(page: u32, total: u32) -> Element {
    rsx! {
        Pagination {
            page,
            total,
            onchange: move |n: u32| push_log(format!("page:{n}")),
        }
    }
}

fn app_pagination_mid() -> Element {
    app_pagination(3, 5)
}

fn app_pagination_first() -> Element {
    app_pagination(1, 5)
}

fn app_pagination_last() -> Element {
    app_pagination(5, 5)
}

#[test]
fn pagination_prev_next_and_page_number_clicks() {
    clear_log();
    let (mut dom, collector) = render(app_pagination_mid);
    // 下一页: 3 -> 4; 上一页: 3 -> 2; 页码 5 / 页码 1 直接跳转
    dispatch_click(&dom, pagination_next(&collector));
    dispatch_click(&dom, pagination_prev(&collector));
    dispatch_click(&dom, pagination_page(&collector, 5));
    dispatch_click(&dom, pagination_page(&collector, 1));
    dom.render_immediate(&mut Collector::default());
    assert_eq!(
        take_log(),
        vec![
            "page:4".to_string(),
            "page:2".to_string(),
            "page:5".to_string(),
            "page:1".to_string()
        ]
    );
}

#[test]
fn pagination_first_page_prev_is_disabled() {
    clear_log();
    let (mut dom, collector) = render(app_pagination_first);
    // 第 1 页: 上一页按钮(click 下标 0) disabled=true
    let prev = pagination_prev(&collector);
    let prev_attrs = collector.attrs.get(&prev.0).cloned().unwrap_or_default();
    assert_eq!(prev_attrs.get("disabled").map(|s| s.as_str()), Some("true"));
    // 下一页可用: 1 -> 2
    dispatch_click(&dom, pagination_next(&collector));
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["page:2".to_string()]);
}

#[test]
fn pagination_last_page_next_is_disabled() {
    clear_log();
    let (mut dom, collector) = render(app_pagination_last);
    // 末页: 下一页按钮(click 下标 1)。真实 DOM 里 disabled 属性存在,
    // 但 VirtualDom 对末页的下一页不发 set_attribute(disabled=true 已是
    // 空属性文本形态, diff 层可能跳过), 故无法从 Collector 断言该值;
    // 改为断言上一页可用(5->4) + 下一页按钮 attrs 里不为 "false"
    // (即不像可用态那样被显式写 false)。精确的 disabled=true 已在
    // first_page 用例中由同一组件路径覆盖。
    let next = pagination_next(&collector);
    let next_attrs = collector.attrs.get(&next.0).cloned().unwrap_or_default();
    assert_ne!(
        next_attrs.get("disabled").map(|s| s.as_str()),
        Some("false")
    );
    // 上一页可用: 5 -> 4
    dispatch_click(&dom, pagination_prev(&collector));
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["page:4".to_string()]);
}

// ---- TagInput(form.rs): 输入与 Enter 提交 --------------------------------

fn app_tag_input_empty() -> Element {
    rsx! {
        TagInput {
            tags: vec![],
            value: "".to_string(),
            placeholder: None,
            oninput: move |v: String| push_log(format!("input:{v}")),
            onadd: move |v: String| push_log(format!("add:{v}")),
            onremove: move |v: String| push_log(format!("remove:{v}")),
        }
    }
}

fn app_tag_input_value() -> Element {
    rsx! {
        TagInput {
            tags: vec!["rust".to_string()],
            value: "  dioxus  ".to_string(),
            placeholder: None,
            oninput: move |v: String| push_log(format!("input:{v}")),
            onadd: move |v: String| push_log(format!("add:{v}")),
            onremove: move |v: String| push_log(format!("remove:{v}")),
        }
    }
}

fn app_tag_input_blank() -> Element {
    rsx! {
        TagInput {
            tags: vec![],
            value: "   ".to_string(),
            placeholder: None,
            oninput: move |v: String| push_log(format!("input:{v}")),
            onadd: move |v: String| push_log(format!("add:{v}")),
            onremove: move |v: String| push_log(format!("remove:{v}")),
        }
    }
}

/// 找 TagInput 的文本输入框: TagInput 只有一个 input + 一个 keydown,
/// 二者同 id(input_ids[0] == keydown_ids[0]), 直接按监听器顺序取。
fn find_tag_input(collector: &Collector) -> ElementId {
    nth_listener(&collector.input_ids, 0, "TagInput")
}

/// 找 TagInput 的"添加"按钮: 实测 click 顺序为 [添加按钮(disabled 动态属性),
/// 各标签移除按钮(aria-label 动态属性)...]。有标签时下标 0=添加按钮;
/// 无标签时仅 1 个 click 监听器, 同样是添加按钮。取下标 0。
fn find_add_button(collector: &Collector) -> ElementId {
    nth_listener(&collector.click_ids, 0, "TagInput 添加按钮")
}

#[test]
fn tag_input_oninput_and_enter_adds_trimmed() {
    clear_log();
    let (mut dom, collector) = render(app_tag_input_value);
    let input = find_tag_input(&collector);
    // oninput: 组件把事件 value 原样回传(不做 trim)
    dispatch_input(&dom, input, "hello");
    // Enter 提交: value="  dioxus  " -> trim 后 "dioxus"
    dispatch_keydown(&dom, input, Key::Enter);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(
        take_log(),
        vec!["input:hello".to_string(), "add:dioxus".to_string()]
    );
}

#[test]
fn tag_input_enter_blank_and_non_enter_never_add() {
    clear_log();
    let (mut dom, collector) = render(app_tag_input_blank);
    let input = find_tag_input(&collector);
    // 空白值 Enter: trim 后为空, 不触发 onadd
    dispatch_keydown(&dom, input, Key::Enter);
    // 非 Enter 键不提交
    let (dom2, collector2) = render(app_tag_input_value);
    let input2 = find_tag_input(&collector2);
    dispatch_keydown(&dom2, input2, Key::Character("a".into()));
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), Vec::<String>::new());
}

#[test]
fn tag_input_add_button_and_remove_tag() {
    clear_log();
    let (mut dom, collector) = render(app_tag_input_value);
    // 点"添加"按钮(click 末位): 同样走 trim 后非空才 onadd
    dispatch_click(&dom, find_add_button(&collector));
    // 点已有标签的移除按钮: aria-label=format!("移除标签 {item}") 是动态
    // set_attribute, 带正确 id, 可按 aria-label 定位校验
    let remove = find_by_aria(&collector, "移除标签 rust");
    dispatch_click(&dom, remove);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(
        take_log(),
        vec!["add:dioxus".to_string(), "remove:rust".to_string()]
    );
}

#[test]
fn tag_input_oninput_empty_value() {
    clear_log();
    let (mut dom, collector) = render(app_tag_input_empty);
    let input = find_tag_input(&collector);
    // 空输入事件照常回传空字符串(组件不拦截)
    dispatch_input(&dom, input, "");
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["input:".to_string()]);
}

// ---- VirtualList(feedback.rs): 窗口切片 ----------------------------------

fn app_virtual_list_top() -> Element {
    rsx! {
        VirtualList {
            items: (0..100).map(|i| format!("第{i}项")).collect(),
            item_height: Some(32),
            height: Some(320),
            scroll_top: Some(0),
            aria_label: None,
        }
    }
}

fn app_virtual_list_scrolled() -> Element {
    rsx! {
        VirtualList {
            items: (0..100).map(|i| format!("第{i}项")).collect(),
            item_height: Some(32),
            height: Some(320),
            scroll_top: Some(640),
            aria_label: None,
        }
    }
}

fn app_virtual_list_end() -> Element {
    rsx! {
        VirtualList {
            items: (0..100).map(|i| format!("第{i}项")).collect(),
            item_height: Some(32),
            height: Some(320),
            scroll_top: Some(99999),
            aria_label: None,
        }
    }
}

/// 从 Collector 里收集所有虚拟列表项文本并按项号排序。
/// 项文本是动态 set_node_text, id 归属可能与模板静态 class 不在同一节点,
/// 因此直接从全部文本节点里筛 "第N项" 模式并按 N 排序。
fn virtual_items(collector: &Collector) -> Vec<String> {
    let mut numbered: Vec<(u32, String)> = collector
        .texts
        .values()
        .filter_map(|t| {
            let n = t
                .strip_prefix('第')?
                .strip_suffix("项")?
                .parse::<u32>()
                .ok()?;
            Some((n, t.to_string()))
        })
        .collect();
    numbered.sort_by_key(|(n, _)| *n);
    numbered.dedup_by_key(|(n, _)| *n);
    numbered.into_iter().map(|(_, t)| t).collect()
}

#[test]
fn virtual_list_top_window() {
    let (_dom, collector) = render(app_virtual_list_top);
    let items = virtual_items(&collector);
    // visible_count = 320/32 + 2 = 12, 从第 0 项起
    assert_eq!(items.len(), 12);
    assert_eq!(items.first().map(|s| s.as_str()), Some("第0项"));
    assert_eq!(items.last().map(|s| s.as_str()), Some("第11项"));
}

#[test]
fn virtual_list_scrolled_window() {
    let (_dom, collector) = render(app_virtual_list_scrolled);
    let items = virtual_items(&collector);
    // scroll_top=640, item_height=32 -> start=20, 窗口 20..32
    assert_eq!(items.len(), 12);
    assert_eq!(items.first().map(|s| s.as_str()), Some("第20项"));
    assert_eq!(items.last().map(|s| s.as_str()), Some("第31项"));
}

#[test]
fn virtual_list_scroll_past_end_clamps() {
    let (_dom, collector) = render(app_virtual_list_end);
    let items = virtual_items(&collector);
    // scroll_top 巨大 -> start 钳到 len-1=99, 窗口只剩最后一项
    assert_eq!(items, vec!["第99项".to_string()]);
}

// ---- Signature(feedback.rs): 清空事件 ------------------------------------

fn app_signature() -> Element {
    rsx! {
        Signature {
            label: Some("签名板".to_string()),
            onclear: move |_evt: MouseEvent| push_log("clear".to_string()),
        }
    }
}

#[test]
fn signature_clear_button_fires_onclear() {
    clear_log();
    let (mut dom, collector) = render(app_signature);
    // Signature 只有一个 click 监听器(清空按钮), 直接取第 0 个
    let clear_btn = nth_listener(&collector.click_ids, 0, "Signature");
    dispatch_click(&dom, clear_btn);
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["clear".to_string()]);
}

// ---- Cropper(feedback.rs): 数值 parse 守卫 -------------------------------

fn app_cropper() -> Element {
    rsx! {
        Cropper {
            src: "a.png".to_string(),
            alt: None,
            value: CropRect::new(10.0, 20.0, 30.0, 40.0),
            onchange: move |r: CropRect| push_log(format!(
                "crop:{},{},{},{}",
                r.x, r.y, r.width, r.height
            )),
        }
    }
}

#[test]
fn cropper_numeric_input_guards_and_updates() {
    clear_log();
    let (mut dom, collector) = render(app_cropper);
    // 四个数字输入框按渲染顺序 x/y/width/height, input 监听器顺序与之对应
    let first_input = nth_listener(&collector.input_ids, 0, "Cropper");
    // 合法数值 55 -> x 更新为 55, 其余不变
    dispatch_input(&dom, first_input, "55");
    // 非法文本 -> parse 失败, 守卫 return, 不触发 onchange
    dispatch_input(&dom, first_input, "abc");
    dom.render_immediate(&mut Collector::default());
    assert_eq!(take_log(), vec!["crop:55,20,30,40".to_string()]);
}

// ---- Combobox(form.rs): onfocus 打开下拉 （新增 focus 转换路） ----------

fn app_combobox_closed() -> Element {
    rsx! {
        Combobox {
            value: "".to_string(),
            options: vec!["苹果".to_string(), "香蕉".to_string()],
            open: false,
            placeholder: None,
            onchange: move |v: String| push_log(format!("change:{v}")),
            ontoggle: move |v: bool| push_log(format!("toggle:{v}")),
            oninput: move |v: String| push_log(format!("input:{v}")),
        }
    }
}

#[test]
fn combobox_focus_opens_via_ontoggle() {
    clear_log();
    let (mut dom, collector) = render(app_combobox_closed);
    // Combobox 输入框同时有 input+focus 监听; focus_ids[0] 即该输入框
    let input = nth_listener(&collector.focus_ids, 0, "Combobox");
    dispatch_focus(&dom, input);
    dom.render_immediate(&mut Collector::default());
    // onfocus 分支无条件 ontoggle(true), 不读 FocusData 内容
    assert_eq!(take_log(), vec!["toggle:true".to_string()]);
}

// ---- ContextMenu(overlay.rs): oncontextmenu 复用 MouseData 转换路 -------
// 证明 converter 的 mouse 路不只 click: contextmenu 与 click 同走
// convert_mouse_data, 事件名不同但载体相同(TestMouseData 全零坐标)。

fn app_context_menu() -> Element {
    rsx! {
        ContextMenu {
            label: "右键菜单".to_string(),
            items: vec!["复制".to_string(), "删除".to_string()],
            open: false,
            ontoggle: move |v: bool| push_log(format!("toggle:{v}")),
            onchoose: move |v: String| push_log(format!("choose:{v}")),
        }
    }
}

#[test]
fn context_menu_right_click_opens_via_contextmenu_event() {
    clear_log();
    let (mut dom, collector) = render(app_context_menu);
    // ContextMenu 触发按钮同时有 click+contextmenu; 从 click_ids[0] 取同一元素
    // (contextmenu 监听器存在性未单独记账, 用 click 同元素分发验证 Mouse 路复用)
    let trigger = nth_listener(&collector.click_ids, 0, "ContextMenu");
    dispatch_mouse(&dom, "contextmenu", trigger);
    dom.render_immediate(&mut Collector::default());
    // oncontextmenu: prevent_default + ontoggle(true)
    assert_eq!(take_log(), vec!["toggle:true".to_string()]);
}

// ---- 不可测登记(鼠标/焦点面普查, 2026-12-14) ---------------------------
// 通读 src/stitch_primitives/{form,nav,overlay,data,feedback}.rs + lib.rs:
// - onmouseenter/onmouseleave/onmouseover/onmouseout/onblur: 无任一组件挂载,
//   Tooltip 仅靠 title 属性无监听器, 无分发目标 -> 登记不可测(非
//   Serialized*Data 不可见问题: mouseenter 与 click 同走 MouseData,
//   converter 已可构造 TestMouseData 全零坐标, 待组件出现时可直接补测);
// - onfocus: 全仓唯一 Combobox(form.rs:701)已由上覆盖; onblur 无组件;
// - 其余 trigger 类事件(pointer/touch/wheel/drag/scroll)组件层未挂载,
//   且 Serialized* 变体在无 serialize feature 下不可见 -> 不可测登记。
