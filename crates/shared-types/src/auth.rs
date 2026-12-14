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

#[cfg(test)]
mod boundary_tests {
    use super::*;

    fn ser<T: serde::Serialize>(v: &T) -> Result<String, String> {
        serde_json::to_string(v).map_err(|e| e.to_string())
    }
    fn de<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    fn user() -> User {
        User {
            id: "u-1".into(),
            username: "alice".into(),
            role: Role::Admin,
            created_at: "2026-01-01T00:00:00.000Z".into(),
        }
    }

    #[test]
    fn exact_json_strings_for_all_auth_dtos() {
        assert_eq!(ser(&user()), Ok(r#"{"id":"u-1","username":"alice","role":"admin","created_at":"2026-01-01T00:00:00.000Z"}"#.to_string()));
        assert_eq!(
            de::<User>(
                r#"{"id":"u-1","username":"alice","role":"admin","created_at":"2026-01-01T00:00:00.000Z"}"#
            ),
            Ok(user())
        );
        let login = LoginRequest {
            username: "alice".into(),
            password: "secret".into(),
        };
        assert_eq!(
            ser(&login),
            Ok(r#"{"username":"alice","password":"secret"}"#.to_string())
        );
        assert_eq!(
            de::<LoginRequest>(r#"{"username":"alice","password":"secret"}"#),
            Ok(login)
        );
        let resp = LoginResponse {
            token: "tok-1".into(),
            user: User {
                role: Role::Operator,
                ..user()
            },
            expires_at: "2026-01-01T08:00:00.000Z".into(),
        };
        assert_eq!(ser(&resp), Ok(r#"{"token":"tok-1","user":{"id":"u-1","username":"alice","role":"operator","created_at":"2026-01-01T00:00:00.000Z"},"expires_at":"2026-01-01T08:00:00.000Z"}"#.to_string()));
        assert_eq!(
            de::<LoginResponse>(
                r#"{"token":"tok-1","user":{"id":"u-1","username":"alice","role":"operator","created_at":"2026-01-01T00:00:00.000Z"},"expires_at":"2026-01-01T08:00:00.000Z"}"#
            ),
            Ok(resp)
        );
        for (role, text) in [
            (Role::Viewer, "viewer"),
            (Role::Operator, "operator"),
            (Role::Admin, "admin"),
        ] {
            let req = CreateUserRequest {
                username: "bob".into(),
                password: "secret".into(),
                role,
            };
            let expected = format!(r#"{{"username":"bob","password":"secret","role":"{text}"}}"#);
            assert_eq!(ser(&req), Ok(expected.clone()));
            assert_eq!(de::<CreateUserRequest>(&expected), Ok(req));
        }
    }

    #[test]
    fn empty_strings_round_trip_exactly_and_no_null_fields_are_emitted() {
        let u = User {
            id: String::new(),
            username: String::new(),
            role: Role::Viewer,
            created_at: String::new(),
        };
        assert_eq!(
            ser(&u),
            Ok(r#"{"id":"","username":"","role":"viewer","created_at":""}"#.to_string())
        );
        assert_eq!(
            de::<User>(r#"{"id":"","username":"","role":"viewer","created_at":""}"#),
            Ok(u)
        );
    }

    #[test]
    fn missing_field_errors_name_the_field() {
        for (json, frag) in [
            (
                r#"{"username":"alice","role":"admin","created_at":"x"}"#,
                "missing field `id`",
            ),
            (
                r#"{"id":"u-1","role":"admin","created_at":"x"}"#,
                "missing field `username`",
            ),
            (
                r#"{"id":"u-1","username":"alice","created_at":"x"}"#,
                "missing field `role`",
            ),
            (
                r#"{"id":"u-1","username":"alice","role":"admin"}"#,
                "missing field `created_at`",
            ),
        ] {
            match de::<User>(json) {
                Ok(_) => assert!(false, "expected missing-field error for {json}"),
                Err(e) => assert!(e.to_string().contains(frag), "{e} should contain {frag}"),
            }
        }
        match de::<LoginResponse>(
            r#"{"token":"t","user":{"id":"u","username":"a","role":"viewer","created_at":"x"}}"#,
        ) {
            Ok(_) => assert!(false),
            Err(e) => assert!(e.to_string().contains("missing field `expires_at`"), "{e}"),
        }
        match de::<LoginRequest>(r#"{"username":"alice"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(e.to_string().contains("missing field `password`"), "{e}"),
        }
    }

    #[test]
    fn type_and_variant_errors_are_precise() {
        match de::<User>(r#"{"id":1,"username":"alice","role":"admin","created_at":"x"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string()
                    .contains("invalid type: integer `1`, expected a string"),
                "{e}"
            ),
        }
        match de::<User>(r#"{"id":"u","username":"alice","role":null,"created_at":"x"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string().contains("expected value at line 1 column 37"),
                "{e}"
            ),
        }
        match de::<CreateUserRequest>(r#"{"username":"bob","password":"s","role":"bogus"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string().contains(
                    "unknown variant `bogus`, expected one of `viewer`, `operator`, `admin`"
                ),
                "{e}"
            ),
        }
        // Duplicate field is rejected.
        match de::<LoginRequest>(r#"{"username":"a","username":"b","password":"s"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(e.to_string().contains("duplicate field `username`"), "{e}"),
        }
        // Trailing characters after a complete value are rejected.
        assert!(
            de::<User>(r#"{"id":"u","username":"a","role":"viewer","created_at":"x"} junk"#)
                .is_err()
        );
    }

    #[test]
    fn extra_unknown_fields_are_ignored_not_rejected() {
        assert_eq!(
            de::<User>(
                r#"{"id":"u-1","username":"alice","role":"admin","created_at":"2026-01-01T00:00:00.000Z","tenant_id":"t-9","extra":[1,2]}"#
            ),
            Ok(user())
        );
        assert_eq!(
            de::<LoginRequest>(r#"{"username":"alice","password":"secret","remember":true}"#),
            Ok(LoginRequest {
                username: "alice".into(),
                password: "secret".into()
            })
        );
    }

    #[test]
    fn role_serde_exact_variants_and_strictness() {
        for (role, text) in [
            (Role::Viewer, "\"viewer\""),
            (Role::Operator, "\"operator\""),
            (Role::Admin, "\"admin\""),
        ] {
            assert_eq!(ser(&role), Ok(text.to_string()));
            assert_eq!(de::<Role>(text), Ok(role));
        }
        for bad in [
            "\"\"",
            "\"ADMIN\"",
            "\" admin\"",
            "\"viewer \"",
            "1",
            "null",
            "true",
        ] {
            assert!(de::<Role>(bad).is_err(), "{bad}");
        }
        match de::<Role>("\"bogus\"") {
            Ok(_) => assert!(false),
            Err(e) => assert!(e.to_string().contains("unknown variant `bogus`"), "{e}"),
        }
        // FromStr stays lenient where serde is strict.
        assert_eq!("ADMIN".parse::<Role>(), Ok(Role::Admin));
        assert_eq!(" viewer".parse::<Role>(), Ok(Role::Viewer));
        assert!("viewer admin".parse::<Role>().is_err());
        assert!("ad-min".parse::<Role>().is_err());
    }
}
