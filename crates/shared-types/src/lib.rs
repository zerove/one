//! shared-types：底座共享类型库。
//!
//! 本 crate 仅依赖 serde / serde_json，按领域拆分为子模块，lib.rs 只做
//! `pub mod` 声明与 `pub use` 再导出，保持 `shared_types::ServiceItem` 等
//! 旧路径完全可用。

pub mod auth;
pub mod page;
pub mod resource;
pub mod service;
pub mod status;
pub mod ticket;

pub use auth::{CreateUserRequest, LoginRequest, LoginResponse, Role, User};
pub use page::Page;
pub use resource::{GenericResource, UpsertResourceRequest};
pub use service::ServiceItem;
pub use status::ServiceStatus;
pub use ticket::{
    CreateTicketRequest, ServiceTicket, TicketStatus, UpdateTicketStatusRequest,
};

/// 列表接口默认分页大小。
pub const DEFAULT_PAGE_LIMIT: u32 = 50;
/// 列表接口允许的最大分页大小。
pub const MAX_PAGE_LIMIT: u32 = 100;

/// 用户名最小长度。
pub const MIN_USERNAME_CHARS: usize = 3;
/// 用户名最大长度。
pub const MAX_USERNAME_CHARS: usize = 64;
/// 密码最小长度。
pub const MIN_PASSWORD_CHARS: usize = 8;
/// 密码最大长度。
pub const MAX_PASSWORD_CHARS: usize = 128;
/// 会话令牌有效期（秒）。
pub const SESSION_TTL_SECONDS: i64 = 8 * 60 * 60;