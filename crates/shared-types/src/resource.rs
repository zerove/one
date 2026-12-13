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
