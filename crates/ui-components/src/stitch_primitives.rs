//! Stitch `Dioxus Fullstack Suite`：跨端纯展示原语的门面模块。
//!
//! 实现按域拆在子模块（`form`/`data`/`overlay`/`feedback`/`nav`），此处统一
//! 再导出保持 `ui_components::stitch_primitives::*` 路径不变。
//! `Card` 由 `ui-components::Card` 提供；状态由调用方持有，变更经 `EventHandler` 上抛。

/// 数据展示域原语。
pub mod data;
/// 反馈与状态域原语。
pub mod feedback;
/// 表单与输入域原语。
pub mod form;
/// 日期/时间与高级复合输入域原语。
pub mod form_advanced;
/// 内联 SVG 图标（字体无关，三端统一）。
pub(crate) mod icon;
/// 导航与布局辅助域原语。
pub mod nav;
/// 浮层与结构件域原语。
pub mod overlay;
#[cfg(test)]
mod tests;

pub use data::*;
pub use feedback::*;
pub use form::*;
pub use form_advanced::*;
pub use nav::*;
pub use overlay::*;

/// 把要喂给事件闭包的字符串转成可共享捕获的形态（`Rc<str>`）。
///
/// Dioxus 的事件闭包要求 `'static` 且是 `FnMut`，无法借用渲染期
/// 的 `&String`，也无法 `move` 出被捕获的值——回调点若直接捕获
/// `String`，每次渲染都要为每项 clone 一份、每次点击再 clone
/// 一份。`FnMut` 闭包只能重复借用捕获值，故用 `Rc<str>` 共享：
/// 渲染期每项一份与 `&str` 同量级的拷贝，点击时才
/// `to_string()` 分配一次。
///
/// `pub(crate)`：仅供本 crate 子模块内部把 props 字符串搬进
/// 事件闭包，不进入公开 API。
pub(crate) fn shared_str(value: &str) -> std::rc::Rc<str> {
    std::rc::Rc::from(value)
}
