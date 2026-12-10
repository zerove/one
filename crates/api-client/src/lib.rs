use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use shared_types::{
    CreateTicketRequest, CreateUserRequest, GenericResource, LoginRequest, LoginResponse, Page,
    ServiceItem, ServiceTicket, TicketStatus, UpsertResourceRequest, User,
};
use std::fmt;
use std::future::Future;
use std::time::Duration;

pub const DEFAULT_API_BASE_URL: &str = "http://127.0.0.1:3000";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    base_url: String,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self::new(DEFAULT_API_BASE_URL)
    }
}

impl ApiConfig {
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim().trim_end_matches('/').to_string();
        Self {
            base_url: if base_url.is_empty() {
                DEFAULT_API_BASE_URL.into()
            } else {
                base_url
            },
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn endpoint(&self, path: impl AsRef<str>) -> String {
        let path = path.as_ref().trim_start_matches('/');
        if path.is_empty() {
            return self.base_url.clone();
        }
        format!("{}/{}", self.base_url.trim_end_matches('/'), path)
    }

    pub fn load() -> Self {
        if let Some(base_url) = configured_base_url() {
            Self::new(base_url)
        } else {
            Self::default()
        }
    }
}

fn configured_base_url() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        js_config()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("API_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
    }
}

#[cfg(target_arch = "wasm32")]
fn js_config() -> Option<String> {
    let window = web_sys::window()?;
    let config =
        js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("__APP_CONFIG__")).ok()?;
    if config.is_null() || config.is_undefined() {
        return None;
    }
    let value = js_sys::Reflect::get(&config, &wasm_bindgen::JsValue::from_str("apiBaseUrl"))
        .ok()?
        .as_string()
        .filter(|value| !value.trim().is_empty());
    value
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    Transport(String),
    Status {
        status: u16,
        code: Option<String>,
        message: String,
    },
    Decode(String),
}

impl ApiError {
    pub fn is_transport(&self) -> bool {
        matches!(self, Self::Transport(_))
    }

    /// 是否为 401 未授权响应。
    pub fn is_unauthorized(&self) -> bool {
        matches!(self, Self::Status { status, .. } if *status == 401)
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(message) => write!(formatter, "connection failed: {message}"),
            Self::Status {
                status,
                code,
                message,
            } => write!(
                formatter,
                "server returned HTTP {status} ({code:?}): {message}"
            ),
            Self::Decode(message) => write!(formatter, "invalid response: {message}"),
        }
    }
}

#[derive(Deserialize)]
struct ErrorEnvelope {
    error: ErrorDetail,
}

#[derive(Deserialize)]
struct ErrorDetail {
    code: String,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOutcome<T> {
    pub value: T,
    pub created: bool,
}

#[derive(Clone)]
pub struct HttpApiClient {
    http: reqwest::Client,
    config: ApiConfig,
    token: Option<String>,
}

impl Default for HttpApiClient {
    fn default() -> Self {
        Self::new(ApiConfig::load())
    }
}

impl HttpApiClient {
    pub fn new(config: ApiConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            config,
            token: None,
        }
    }

    pub fn load() -> Self {
        Self::new(ApiConfig::load())
    }

    pub fn config(&self) -> &ApiConfig {
        &self.config
    }

    /// 返回一个携带给定令牌的客户端副本。
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        let token = token.into();
        let token = token.trim();
        self.token = if token.is_empty() {
            None
        } else {
            Some(token.to_string())
        };
        self
    }

    /// 当前令牌，未登录时为 `None`。
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    /// 为请求按需注入 `Authorization: Bearer <token>`。
    fn authorize(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match self.token.as_deref() {
            Some(token) => {
                request.header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"))
            }
            None => request,
        }
    }

    async fn decode<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, ApiError> {
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            let detail = serde_json::from_str::<ErrorEnvelope>(&body)
                .ok()
                .map(|envelope| envelope.error);
            return Err(ApiError::Status {
                status: status.as_u16(),
                code: detail.as_ref().map(|detail| detail.code.clone()),
                message: detail
                    .map(|detail| detail.message)
                    .unwrap_or_else(|| body.clone()),
            });
        }
        response
            .json::<T>()
            .await
            .map_err(|error| ApiError::Decode(error.to_string()))
    }

    async fn send<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, ApiError> {
        let response = self
            .authorize(request)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        Self::decode(response).await
    }

    async fn send_with_status<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<(reqwest::StatusCode, T), ApiError> {
        let response = self
            .authorize(request)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        let status = response.status();
        let value = Self::decode(response).await?;
        Ok((status, value))
    }

    /// 全栈工作台 `SyncCount`：`POST /api/workspace/sync`，返回服务端已同步实例数。
    pub async fn sync_count(&self, instances: u32) -> Result<u32, ApiError> {
        self.send(
            self.http
                .post(self.config.endpoint("api/workspace/sync"))
                .json(&serde_json::json!({ "instances": instances })),
        )
        .await
    }

    /// 登录并返回令牌与用户信息。
    pub async fn login(&self, request: &LoginRequest) -> Result<LoginResponse, ApiError> {
        self.send(
            self.http
                .post(self.config.endpoint("api/auth/login"))
                .json(request),
        )
        .await
    }

    /// 登出当前令牌。
    pub async fn logout(&self) -> Result<(), ApiError> {
        let response = self
            .authorize(self.http.post(self.config.endpoint("api/auth/logout")))
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        Self::decode_empty(response).await
    }

    /// 查询当前登录用户。
    pub async fn me(&self) -> Result<User, ApiError> {
        self.send(self.http.get(self.config.endpoint("api/auth/me")))
            .await
    }

    /// 列出用户（需管理员权限）。
    pub async fn list_users(&self, limit: u32, offset: u32) -> Result<Page<User>, ApiError> {
        self.send(
            self.http
                .get(self.config.endpoint("api/users"))
                .query(&[("limit", limit.to_string()), ("offset", offset.to_string())]),
        )
        .await
    }

    /// 创建用户（需管理员权限）。
    pub async fn create_user(&self, request: &CreateUserRequest) -> Result<User, ApiError> {
        let (status, value) = self
            .send_with_status(
                self.http
                    .post(self.config.endpoint("api/users"))
                    .json(request),
            )
            .await?;
        // 契约要求 POST /api/users -> 201；非 201 视为错误（不仅 debug_assert）。
        if status != reqwest::StatusCode::CREATED {
            return Err(ApiError::Status {
                status: status.as_u16(),
                code: None,
                message: format!("expected 201 Created, got {status}"),
            });
        }
        Ok(value)
    }

    /// 删除用户（需管理员权限）。
    pub async fn delete_user(&self, user_id: &str) -> Result<(), ApiError> {
        let response = self
            .authorize(self.http.delete(self.config.endpoint(format!(
                "api/users/{}",
                percent_encoding::utf8_percent_encode(user_id, percent_encoding::NON_ALPHANUMERIC)
            ))))
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        Self::decode_empty(response).await
    }

    /// 解码无响应体（204）的结果，非成功状态映射为 `ApiError`。
    async fn decode_empty(response: reqwest::Response) -> Result<(), ApiError> {
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let body = response.text().await.unwrap_or_default();
        let detail = serde_json::from_str::<ErrorEnvelope>(&body)
            .ok()
            .map(|envelope| envelope.error);
        Err(ApiError::Status {
            status: status.as_u16(),
            code: detail.as_ref().map(|detail| detail.code.clone()),
            message: detail.map(|detail| detail.message).unwrap_or(body),
        })
    }

    pub async fn list_services(
        &self,
        category: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<ServiceItem>, ApiError> {
        let mut request = self
            .http
            .get(self.config.endpoint("api/services"))
            .query(&[("limit", limit.to_string()), ("offset", offset.to_string())]);
        if let Some(category) = category {
            request = request.query(&[("category", category.to_string())]);
        }
        self.send(request).await
    }

    pub async fn register_service(
        &self,
        item: &ServiceItem,
    ) -> Result<SaveOutcome<ServiceItem>, ApiError> {
        let (status, value) = self
            .send_with_status(
                self.http
                    .post(self.config.endpoint("api/services"))
                    .json(item),
            )
            .await?;
        Ok(SaveOutcome {
            value,
            created: status == reqwest::StatusCode::CREATED,
        })
    }

    pub async fn get_service(&self, service_id: &str) -> Result<ServiceItem, ApiError> {
        self.send(self.http.get(self.config.endpoint(format!(
            "api/services/{}",
            percent_encoding::utf8_percent_encode(service_id, percent_encoding::NON_ALPHANUMERIC)
        ))))
        .await
    }

    pub async fn create_ticket(
        &self,
        request: &CreateTicketRequest,
    ) -> Result<ServiceTicket, ApiError> {
        self.send(
            self.http
                .post(self.config.endpoint("api/tickets"))
                .json(request),
        )
        .await
    }

    pub async fn list_tickets(
        &self,
        service_id: Option<&str>,
        status: Option<TicketStatus>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<ServiceTicket>, ApiError> {
        let mut query = Vec::new();
        if let Some(service_id) = service_id {
            query.push(("service_id", service_id.to_string()));
        }
        if let Some(status) = status {
            query.push(("status", status.as_str().to_string()));
        }
        query.push(("limit", limit.to_string()));
        query.push(("offset", offset.to_string()));
        self.send(
            self.http
                .get(self.config.endpoint("api/tickets"))
                .query(&query),
        )
        .await
    }

    pub async fn update_ticket_status(
        &self,
        ticket_id: &str,
        status: TicketStatus,
    ) -> Result<ServiceTicket, ApiError> {
        let request = self
            .http
            .patch(self.config.endpoint(format!(
                "api/tickets/{}",
                percent_encoding::utf8_percent_encode(
                    ticket_id,
                    percent_encoding::NON_ALPHANUMERIC
                )
            )))
            .json(&UpdateTicketStatusRequest { status });
        self.send(request).await
    }

    pub async fn list_resources(
        &self,
        kind: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<GenericResource>, ApiError> {
        let mut request = self
            .http
            .get(self.config.endpoint("api/resources"))
            .query(&[("limit", limit.to_string()), ("offset", offset.to_string())]);
        if let Some(kind) = kind {
            request = request.query(&[("kind", kind.to_string())]);
        }
        self.send(request).await
    }

    pub async fn upsert_resource(
        &self,
        request: &UpsertResourceRequest,
    ) -> Result<GenericResource, ApiError> {
        self.send(
            self.http
                .post(self.config.endpoint("api/resources"))
                .json(request),
        )
        .await
    }

    pub async fn get_resource(&self, resource_id: &str) -> Result<GenericResource, ApiError> {
        self.send(self.http.get(self.config.endpoint(format!(
            "api/resources/{}",
            percent_encoding::utf8_percent_encode(resource_id, percent_encoding::NON_ALPHANUMERIC)
        ))))
        .await
    }

    pub async fn delete_resource(&self, resource_id: &str) -> Result<(), ApiError> {
        let response = self
            .authorize(self.http.delete(self.config.endpoint(format!(
                "api/resources/{}",
                percent_encoding::utf8_percent_encode(
                    resource_id,
                    percent_encoding::NON_ALPHANUMERIC
                )
            ))))
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| ApiError::Transport(error.to_string()))?;
        Self::decode_empty(response).await
    }
}

#[derive(Serialize)]
struct UpdateTicketStatusRequest {
    status: TicketStatus,
}

pub trait PageClient: Clone + 'static {
    fn list_services(
        &self,
        limit: u32,
        offset: u32,
    ) -> impl Future<Output = Result<Page<ServiceItem>, ApiError>>;

    fn list_tickets(
        &self,
        limit: u32,
        offset: u32,
    ) -> impl Future<Output = Result<Page<ServiceTicket>, ApiError>>;
}

impl PageClient for HttpApiClient {
    async fn list_services(&self, limit: u32, offset: u32) -> Result<Page<ServiceItem>, ApiError> {
        self.list_services(None, limit, offset).await
    }

    async fn list_tickets(&self, limit: u32, offset: u32) -> Result<Page<ServiceTicket>, ApiError> {
        self.list_tickets(None, None, limit, offset).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_normalizes_base_url() {
        assert_eq!(
            ApiConfig::new("http://127.0.0.1:3000/").base_url(),
            "http://127.0.0.1:3000"
        );
        assert_eq!(
            ApiConfig::new(" ").base_url(),
            ApiConfig::default().base_url()
        );
    }

    #[test]
    fn endpoint_joins_paths() {
        let config = ApiConfig::new("http://example.com");
        assert_eq!(
            config.endpoint("api/services"),
            "http://example.com/api/services"
        );
        assert_eq!(
            config.endpoint("/api/tickets"),
            "http://example.com/api/tickets"
        );
        assert_eq!(config.endpoint(""), "http://example.com");
    }

    #[test]
    fn error_display_is_helpful() {
        assert_eq!(
            ApiError::Transport("offline".into()).to_string(),
            "connection failed: offline"
        );
    }

    #[test]
    fn with_token_trims_and_exposes_token() {
        let client = HttpApiClient::new(ApiConfig::new("http://example.com"));
        assert_eq!(client.token(), None);
        let client = client.with_token("  ");
        assert_eq!(client.token(), None);
        let client = client.with_token(" abc ");
        assert_eq!(client.token(), Some("abc"));
    }

    #[test]
    fn authorize_injects_bearer_header() {
        let client = HttpApiClient::new(ApiConfig::new("http://example.com"));
        let request = client
            .authorize(client.http.get(client.config.endpoint("api/auth/me")))
            .build()
            .unwrap();
        assert!(!request
            .headers()
            .contains_key(reqwest::header::AUTHORIZATION));

        let client = client.with_token("tok-1");
        let request = client
            .authorize(client.http.get(client.config.endpoint("api/auth/me")))
            .build()
            .unwrap();
        assert_eq!(
            request
                .headers()
                .get(reqwest::header::AUTHORIZATION)
                .unwrap(),
            "Bearer tok-1"
        );
    }

    #[test]
    fn is_unauthorized_only_for_401() {
        let unauthorized = ApiError::Status {
            status: 401,
            code: Some("unauthorized".into()),
            message: "unauthorized".into(),
        };
        assert!(unauthorized.is_unauthorized());
        assert!(!ApiError::Transport("offline".into()).is_unauthorized());
        assert!(!ApiError::Status {
            status: 403,
            code: Some("forbidden".into()),
            message: "forbidden".into(),
        }
        .is_unauthorized());
    }

    #[derive(Debug)]
    struct FakeServiceClient {
        page: Result<Page<ServiceItem>, ApiError>,
    }

    impl Clone for FakeServiceClient {
        fn clone(&self) -> Self {
            Self {
                page: self.page.clone(),
            }
        }
    }

    impl FakeServiceClient {
        fn ok(page: Page<ServiceItem>) -> Self {
            Self { page: Ok(page) }
        }
    }

    impl PageClient for FakeServiceClient {
        async fn list_services(
            &self,
            _limit: u32,
            _offset: u32,
        ) -> Result<Page<ServiceItem>, ApiError> {
            self.page.clone()
        }

        async fn list_tickets(
            &self,
            _limit: u32,
            _offset: u32,
        ) -> Result<Page<ServiceTicket>, ApiError> {
            Err(ApiError::Transport("not used in this test".into()))
        }
    }

    #[tokio::test]
    async fn fake_client_roundtrips_pages() {
        let page = Page {
            items: vec![],
            total: 0,
            limit: 9,
            offset: 0,
        };
        let client = FakeServiceClient::ok(page.clone());
        assert_eq!(client.list_services(9, 0).await.unwrap(), page);
    }

    #[allow(dead_code)]
    fn assert_shared_types_serialize() {
        let service = ServiceItem {
            id: "svc".into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec![],
            status: shared_types::ServiceStatus::Healthy,
            latency_ms: 0,
            description: "".into(),
        };
        let json = serde_json::to_string(&service).unwrap();
        assert!(json.contains("svc"));
    }
}
