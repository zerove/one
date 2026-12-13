use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// 用户角色，决定权限位。
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    #[default]
    Viewer,
    Operator,
    Admin,
}

impl Role {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Operator => "operator",
            Self::Admin => "admin",
        }
    }

    /// 是否具备写权限（Operator 或 Admin）。
    pub const fn can_write(&self) -> bool {
        matches!(self, Self::Operator | Self::Admin)
    }

    /// 是否具备用户管理权限（仅 Admin）。
    pub const fn can_manage_users(&self) -> bool {
        matches!(self, Self::Admin)
    }
}

impl fmt::Display for Role {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Role {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "viewer" => Ok(Self::Viewer),
            "operator" => Ok(Self::Operator),
            "admin" => Ok(Self::Admin),
            _ => Err(()),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub username: String,
    pub role: Role,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
    pub expires_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    pub role: Role,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_serializes_as_lowercase() {
        assert_eq!(serde_json::to_string(&Role::Viewer).unwrap(), "\"viewer\"");
        assert_eq!(
            serde_json::to_string(&Role::Operator).unwrap(),
            "\"operator\""
        );
        assert_eq!(serde_json::to_string(&Role::Admin).unwrap(), "\"admin\"");
    }

    #[test]
    fn role_parses_case_insensitively() {
        assert_eq!("Admin".parse::<Role>(), Ok(Role::Admin));
        assert_eq!("operator".parse::<Role>(), Ok(Role::Operator));
        assert!("bogus".parse::<Role>().is_err());
    }

    #[test]
    fn role_permission_bits() {
        assert!(!Role::Viewer.can_write());
        assert!(!Role::Viewer.can_manage_users());

        assert!(Role::Operator.can_write());
        assert!(!Role::Operator.can_manage_users());

        assert!(Role::Admin.can_write());
        assert!(Role::Admin.can_manage_users());
    }

    #[test]
    fn user_round_trips_through_json() {
        let user = User {
            id: "u-1".into(),
            username: "alice".into(),
            role: Role::Admin,
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        let json = serde_json::to_string(&user).unwrap();
        assert_eq!(serde_json::from_str::<User>(&json).unwrap(), user);
    }

    #[test]
    fn login_response_round_trips_through_json() {
        let response = LoginResponse {
            token: "tok-1".into(),
            user: User {
                id: "u-1".into(),
                username: "alice".into(),
                role: Role::Operator,
                created_at: "2026-01-01T00:00:00.000Z".into(),
            },
            expires_at: "2026-01-01T08:00:00.000Z".into(),
        };
        let json = serde_json::to_string(&response).unwrap();
        assert_eq!(
            serde_json::from_str::<LoginResponse>(&json).unwrap(),
            response
        );
    }

    #[test]
    fn login_request_round_trips_through_json() {
        let request = LoginRequest {
            username: "alice".into(),
            password: "secret".into(),
        };
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(
            serde_json::from_str::<LoginRequest>(&json).unwrap(),
            request
        );
    }

    #[test]
    fn create_user_request_round_trips_through_json() {
        let request = CreateUserRequest {
            username: "bob".into(),
            password: "secret".into(),
            role: Role::Viewer,
        };
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(
            serde_json::from_str::<CreateUserRequest>(&json).unwrap(),
            request
        );
    }

    #[test]
    fn role_display_default_trim_and_strict_serde_boundary() {
        for (role, text) in [
            (Role::Viewer, "viewer"),
            (Role::Operator, "operator"),
            (Role::Admin, "admin"),
        ] {
            assert_eq!(role.as_str(), text);
            assert_eq!(role.to_string(), text);
            assert_eq!(
                format!(" {} ", text.to_uppercase()).parse::<Role>(),
                Ok(role)
            );
        }
        assert_eq!(Role::default(), Role::Viewer);
        assert!("".parse::<Role>().is_err());
        assert!(" viewerx ".parse::<Role>().is_err());
        // Serde (rename_all = lowercase) is strict, unlike FromStr.
        assert!(serde_json::from_str::<Role>("\"Admin\"").is_err());
        assert!(serde_json::from_str::<Role>("\"bogus\"").is_err());
        // Missing role in CreateUserRequest is rejected, not defaulted.
        assert!(serde_json::from_str::<CreateUserRequest>(
            r#"{"username":"bob","password":"secret"}"#
        )
        .is_err());
    }
}
