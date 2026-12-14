use serde::{Deserialize, Serialize};

/// 领域无关的通用资源记录。
///
/// 任何业务实体都可以建模为 `GenericResource`：`kind` 选择实体类型（例如
/// `user`、`order`、`article`），`data` 承载任意 JSON 负载。这让底座不绑定
/// 任何特定领域，同时仍能为新应用提供开箱即用的持久化与 API 路径。
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GenericResource {
    pub id: String,
    pub kind: String,
    pub data: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

/// 用于创建或替换 [`GenericResource`] 的请求体。
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UpsertResourceRequest {
    pub id: String,
    pub kind: String,
    pub data: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_resource_and_upsert_round_trip_through_json() {
        let resource = GenericResource {
            id: "r-1".into(),
            kind: "order".into(),
            data: serde_json::json!({"amount": 42, "nested": {"tags": ["a", "b"]}}),
            created_at: "2026-01-01T00:00:00.000Z".into(),
            updated_at: "2026-01-02T00:00:00.000Z".into(),
        };
        let json = serde_json::to_string(&resource).unwrap();
        assert_eq!(
            serde_json::from_str::<GenericResource>(&json).unwrap(),
            resource
        );

        // Null / array payloads are valid `data` and must not be coerced.
        let upsert = UpsertResourceRequest {
            id: "r-2".into(),
            kind: "article".into(),
            data: serde_json::Value::Null,
        };
        let json = serde_json::to_string(&upsert).unwrap();
        assert_eq!(
            serde_json::from_str::<UpsertResourceRequest>(&json).unwrap(),
            upsert
        );
        let array_upsert = UpsertResourceRequest {
            id: "r-3".into(),
            kind: "batch".into(),
            data: serde_json::json!([1, true, "x"]),
        };
        let json = serde_json::to_string(&array_upsert).unwrap();
        assert_eq!(
            serde_json::from_str::<UpsertResourceRequest>(&json).unwrap(),
            array_upsert
        );
        // Missing `data` is rejected rather than defaulted.
        assert!(
            serde_json::from_str::<UpsertResourceRequest>(r#"{"id":"r-4","kind":"order"}"#)
                .is_err()
        );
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

    #[test]
    fn exact_json_for_scalar_array_and_null_data() {
        let r = GenericResource {
            id: "r-1".into(),
            kind: "order".into(),
            data: serde_json::json!(42),
            created_at: "c".into(),
            updated_at: "u".into(),
        };
        assert_eq!(
            ser(&r),
            Ok(
                r#"{"id":"r-1","kind":"order","data":42,"created_at":"c","updated_at":"u"}"#
                    .to_string()
            )
        );
        assert_eq!(
            de::<GenericResource>(
                r#"{"id":"r-1","kind":"order","data":42,"created_at":"c","updated_at":"u"}"#
            ),
            Ok(r)
        );
        for (data, frag) in [
            (serde_json::Value::Null, "null"),
            (serde_json::json!(true), "true"),
            (serde_json::json!(1.5), "1.5"),
            (serde_json::json!("x"), r#""x""#),
            (serde_json::json!([1, true, "x"]), r#"[1,true,"x"]"#),
            (serde_json::json!({"amount": 42}), r#"{"amount":42}"#),
        ] {
            let up = UpsertResourceRequest {
                id: "r-2".into(),
                kind: "k".into(),
                data,
            };
            let expected = format!(r#"{{"id":"r-2","kind":"k","data":{frag}}}"#);
            assert_eq!(ser(&up), Ok(expected.clone()));
            assert_eq!(de::<UpsertResourceRequest>(&expected), Ok(up));
        }
    }

    #[test]
    fn missing_and_type_errors_and_extra_fields() {
        for (json, frag) in [
            (
                r#"{"kind":"order","data":null,"created_at":"c","updated_at":"u"}"#,
                "missing field `id`",
            ),
            (
                r#"{"id":"r","data":null,"created_at":"c","updated_at":"u"}"#,
                "missing field `kind`",
            ),
            (
                r#"{"id":"r","kind":"order","created_at":"c","updated_at":"u"}"#,
                "missing field `data`",
            ),
            (
                r#"{"id":"r","kind":"order","data":null,"updated_at":"u"}"#,
                "missing field `created_at`",
            ),
            (
                r#"{"id":"r","kind":"order","data":null,"created_at":"c"}"#,
                "missing field `updated_at`",
            ),
        ] {
            match de::<GenericResource>(json) {
                Ok(_) => assert!(false, "{json}"),
                Err(e) => assert!(e.to_string().contains(frag), "{e}"),
            }
        }
        match de::<UpsertResourceRequest>(r#"{"id":7,"kind":"k","data":null}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string()
                    .contains("invalid type: integer `7`, expected a string"),
                "{e}"
            ),
        }
        assert!(de::<UpsertResourceRequest>(r#"{"id":"r","kind":"k"}"#).is_err());
        // Extra field ignored; null data stays Value::Null, not missing.
        assert_eq!(
            de::<UpsertResourceRequest>(r#"{"id":"r","kind":"k","data":null,"version":3}"#),
            Ok(UpsertResourceRequest {
                id: "r".into(),
                kind: "k".into(),
                data: serde_json::Value::Null
            })
        );
    }
}
