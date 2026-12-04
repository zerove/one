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
