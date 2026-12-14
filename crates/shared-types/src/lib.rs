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
pub use ticket::{CreateTicketRequest, ServiceTicket, TicketStatus, UpdateTicketStatusRequest};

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

#[cfg(test)]
mod boundary_tests {
    use super::*;

    fn ser<T: serde::Serialize>(v: &T) -> Result<String, String> {
        serde_json::to_string(v).map_err(|e| e.to_string())
    }
    fn de<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    #[test]
    fn constants_have_exact_values_and_ordering() {
        assert_eq!(DEFAULT_PAGE_LIMIT, 50);
        assert_eq!(MAX_PAGE_LIMIT, 100);
        const { assert!(DEFAULT_PAGE_LIMIT < MAX_PAGE_LIMIT) }
        assert_eq!(MIN_USERNAME_CHARS, 3);
        assert_eq!(MAX_USERNAME_CHARS, 64);
        const { assert!(MIN_USERNAME_CHARS < MAX_USERNAME_CHARS) }
        assert_eq!(MIN_PASSWORD_CHARS, 8);
        assert_eq!(MAX_PASSWORD_CHARS, 128);
        const { assert!(MIN_PASSWORD_CHARS < MAX_PASSWORD_CHARS) }
        assert_eq!(SESSION_TTL_SECONDS, 28_800);
        assert_eq!(SESSION_TTL_SECONDS, 8 * 60 * 60);
    }

    #[test]
    fn length_boundaries_are_delimited_in_chars_not_bytes() {
        // One below / at / above each bound, counted with chars() - the
        // semantic downstream validators rely on. No validator lives in
        // this crate; these pin the constants that define the boundaries.
        for (n, ok) in [
            (MIN_USERNAME_CHARS - 1, false),
            (MIN_USERNAME_CHARS, true),
            (MAX_USERNAME_CHARS, true),
            (MAX_USERNAME_CHARS + 1, false),
        ] {
            let s = "a".repeat(n);
            assert_eq!(s.chars().count(), n);
            assert_eq!(
                s.chars().count() >= MIN_USERNAME_CHARS && s.chars().count() <= MAX_USERNAME_CHARS,
                ok,
                "username chars={n}"
            );
        }
        for (n, ok) in [
            (MIN_PASSWORD_CHARS - 1, false),
            (MIN_PASSWORD_CHARS, true),
            (MAX_PASSWORD_CHARS, true),
            (MAX_PASSWORD_CHARS + 1, false),
        ] {
            let s = "a".repeat(n);
            assert_eq!(
                s.chars().count() >= MIN_PASSWORD_CHARS && s.chars().count() <= MAX_PASSWORD_CHARS,
                ok,
                "password chars={n}"
            );
        }
        // Multi-byte: 3 x 'é' is 3 chars but 6 bytes - valid min username
        // by chars, would be miscounted by bytes.
        let e_acute = "é".repeat(MIN_USERNAME_CHARS);
        assert_eq!(e_acute.chars().count(), MIN_USERNAME_CHARS);
        assert_eq!(e_acute.len(), 2 * MIN_USERNAME_CHARS);
        assert!(e_acute.len() != e_acute.chars().count());
        // 4-byte emoji at max password length: 128 chars, 512 bytes.
        let crabs = "🦀".repeat(MAX_PASSWORD_CHARS);
        assert_eq!(crabs.chars().count(), MAX_PASSWORD_CHARS);
        assert_eq!(crabs.len(), 4 * MAX_PASSWORD_CHARS);
        // Empty string is below every minimum.
        assert_eq!("".chars().count(), 0);
        const { assert!(0 < MIN_USERNAME_CHARS && 0 < MIN_PASSWORD_CHARS) }
    }

    #[test]
    fn boundary_length_strings_round_trip_through_dtos() {
        for n in [MIN_USERNAME_CHARS, MAX_USERNAME_CHARS] {
            let req = LoginRequest {
                username: "é".repeat(n),
                password: "structural-check".into(),
            };
            match ser(&req) {
                Ok(json) => assert_eq!(de::<LoginRequest>(&json), Ok(req)),
                Err(e) => panic!("{e}"),
            }
        }
        for n in [MIN_PASSWORD_CHARS, MAX_PASSWORD_CHARS] {
            let req = CreateUserRequest {
                username: "bob".into(),
                password: "🦀".repeat(n),
                role: Role::Viewer,
            };
            match ser(&req) {
                Ok(json) => assert_eq!(de::<CreateUserRequest>(&json), Ok(req)),
                Err(e) => panic!("{e}"),
            }
        }
        // Page built from the pinned constants serializes with them verbatim.
        let page = Page::<u32> {
            items: vec![],
            total: 0,
            limit: MAX_PAGE_LIMIT,
            offset: 0,
        };
        assert_eq!(
            ser(&page),
            Ok(r#"{"items":[],"total":0,"limit":100,"offset":0}"#.to_string())
        );
        let page = Page::<u32> {
            items: vec![],
            total: 0,
            limit: DEFAULT_PAGE_LIMIT,
            offset: 0,
        };
        assert_eq!(
            ser(&page),
            Ok(r#"{"items":[],"total":0,"limit":50,"offset":0}"#.to_string())
        );
    }
}
