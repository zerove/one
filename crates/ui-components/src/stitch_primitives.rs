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
/// 导航与布局辅助域原语。
pub mod nav;
/// 浮层与结构件域原语。
pub mod overlay;
#[cfg(test)]
mod tests;

pub use data::*;
pub use feedback::*;
pub use form::*;
pub use nav::*;
pub use overlay::*;
