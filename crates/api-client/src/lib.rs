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
/// 连接超时上限（原生端 ClientBuilder）：须显著小于 `REQUEST_TIMEOUT`，
/// 停服时连接失败应快速归类为连接错误，而不是等总超时后像后端忙。
/// Round 26 实证：与总超时同为 5s 时高负载下总超时竞速先触发，
/// reqwest 报 `(is_connect=false, is_timeout=true)` 误归 Timeout；
/// 拉开到 2s 后连接阶段超时由 connect_timeout 先行报 TimedOut+connect
/// 来源，`classify_transport` 的 is_connect 优先规则才生效。
#[cfg(not(target_arch = "wasm32"))]
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
/// 登录/恢复会话专用超时：服务端 PBKDF2 校验在机器高负载下可达数秒，
/// 用全局 5s 会把成功登录误报为连不上后端，故 login/me 放长到 30s。
const AUTH_TIMEOUT: Duration = Duration::from_secs(30);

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
    /// 请求超时：后端可达但在超时内未响应（如 PBKDF2 高负载校验），
    /// 与连接拒绝的 `Transport` 区分，调用方提示稍后重试而非后端未启动。
    Timeout(String),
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

    /// 是否为请求超时（后端可达但未在超时内响应）。
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Timeout(_))
    }

    /// 是否为传输层失败（连接拒绝/DNS 等，含超时）。
    pub fn is_connect_failure(&self) -> bool {
        matches!(self, Self::Transport(_) | Self::Timeout(_))
    }

    /// HTTP 状态码（仅 `Status` 变体有）。
    pub fn status_code(&self) -> Option<u16> {
        match self {
            Self::Status { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// 是否为 401 未授权响应。
    pub fn is_unauthorized(&self) -> bool {
        self.status_code() == Some(401)
    }

    /// 是否为 403 已登录但权限不足。
    pub fn is_forbidden(&self) -> bool {
        self.status_code() == Some(403)
    }

    /// 是否为 400 请求不合法（校验失败等）。
    pub fn is_bad_request(&self) -> bool {
        self.status_code() == Some(400)
    }

    /// 是否为 404 资源或路由不存在。
    pub fn is_not_found(&self) -> bool {
        self.status_code() == Some(404)
    }

    /// 是否为 405 方法不允许。
    pub fn is_method_not_allowed(&self) -> bool {
        self.status_code() == Some(405)
    }

    /// 是否为 409 状态冲突（如重复创建）。
    pub fn is_conflict(&self) -> bool {
        self.status_code() == Some(409)
    }

    /// 是否为 3xx 重定向（默认不跟随，视为契约错误交由调用方处理）。
    pub fn is_redirect(&self) -> bool {
        matches!(self.status_code(), Some(300..=399))
    }

    /// 是否为 5xx 服务端错误。
    pub fn is_server_error(&self) -> bool {
        matches!(self.status_code(), Some(500..=599))
    }

    /// 是否适合短暂重试：传输错误、超时或 429/502/503/504。
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Transport(_) | Self::Timeout(_) => true,
            Self::Status { status, .. } => matches!(status, 429 | 502 | 503 | 504),
            Self::Decode(_) => false,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(message) => write!(formatter, "connection failed: {message}"),
            Self::Timeout(message) => write!(formatter, "request timed out: {message}"),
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

/// 错误响应体展示上限：非信封 body（如 axum 提取器默认文本）截断，避免刷屏。
const ERROR_BODY_LIMIT: usize = 200;

/// 由状态码与响应体统一构造 `ApiError::Status`：
/// 信封 `{error:{code,message}}` 优先；无信封时按状态码回退默认 code，
/// message 取截断后的 body，body 为空则用状态文本。
fn status_error(status: u16, body: &str) -> ApiError {
    let detail = serde_json::from_str::<ErrorEnvelope>(body)
        .ok()
        .map(|envelope| envelope.error);
    let (code, message) = match detail {
        Some(detail) => (
            Some(truncate(&detail.code, ERROR_BODY_LIMIT)),
            truncate(&detail.message, ERROR_BODY_LIMIT),
        ),
        None => {
            let text = body.trim();
            let message = if text.is_empty() {
                status_text(status)
            } else {
                truncate(text, ERROR_BODY_LIMIT)
            };
            (Some(default_code(status).to_string()), message)
        }
    };
    ApiError::Status {
        status,
        code,
        message,
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push_str("...");
    out
}

/// 服务端 `ApiError` 映射的默认 code（与 api-server 的 code 表保持一致）。
fn default_code(status: u16) -> &'static str {
    match status {
        400 => "validation_error",
        401 => "unauthorized",
        403 => "forbidden",
        404 => "not_found",
        405 => "method_not_allowed",
        409 => "conflict",
        500 => "internal_error",
        _ => "http_error",
    }
}

fn status_text(status: u16) -> String {
    match status {
        400 => "HTTP 400 Bad Request".to_string(),
        401 => "HTTP 401 Unauthorized".to_string(),
        403 => "HTTP 403 Forbidden".to_string(),
        404 => "HTTP 404 Not Found".to_string(),
        405 => "HTTP 405 Method Not Allowed".to_string(),
        409 => "HTTP 409 Conflict".to_string(),
        429 => "HTTP 429 Too Many Requests".to_string(),
        500 => "HTTP 500 Internal Server Error".to_string(),
        502 => "HTTP 502 Bad Gateway".to_string(),
        503 => "HTTP 503 Service Unavailable".to_string(),
        504 => "HTTP 504 Gateway Timeout".to_string(),
        other => format!("HTTP {other}"),
    }
}

/// 传输错误分类决策（纯函数，无 IO / 无 reqwest 依赖，可表驱动单测）：
///
/// 规则（优先级固定，与 `connect_timeout` 语义一致）：
/// 1. `is_connect` 为真 → `Transport`（优先）。
/// 2. 仅 `is_timeout` 为真 → `Timeout`。
/// 3. 都为假 → `Transport`。
///
/// `is_connect` 与 `is_timeout` 同时为真在 reqwest/hyper 语义下表示
/// 「连接阶段超时」：`connect_timeout` 在 TCP 连接建立前到期时，hyper
/// 以 TimedOut 为内层错误并保留 connect 来源，reqwest 的 `is_connect()`
/// 与 `is_timeout()` 因此同时为真。这类停服/不可达必须归 `Transport`，
/// 不能误报为「后端可达但忙」的 `Timeout`；只有连接已建立、请求总超时
/// 到期时才仅 `is_timeout` 为真，归 `Timeout`。
fn classify_transport(is_connect: bool, is_timeout: bool, message: &str) -> ApiError {
    if is_connect {
        ApiError::Transport(message.to_string())
    } else if is_timeout {
        ApiError::Timeout(message.to_string())
    } else {
        ApiError::Transport(message.to_string())
    }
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
        // 不跟随重定向：3xx 交给 decode 变成结构化 Status 错误，避免静默掩盖契约错误。
        // wasm 端：reqwest 的 wasm ClientBuilder 不提供 redirect/connect_timeout
        // 配置（平台限制），`Client::new()` 无法施加 Policy::none，连接错误分类
        // 也只能按是否超时归类（见 transport_error 的 wasm 版本）；重定向行为由
        // 平台 fetch 决定，此端不承诺 Policy::none 语义。
        #[cfg(not(target_arch = "wasm32"))]
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            // 连接单独限时：停服时 connect 会被默认 tcp_user_timeout(30s)
            // 判为 TimedOut，与请求超时同形；限时后走 is_connect 归 Transport。
            .connect_timeout(CONNECT_TIMEOUT)
            .build()
            // builder 只用硬编码策略、无用户输入，正常环境不会失败；失败意味着
            // TLS 后端/系统证书等运行时初始化不可用。此时必须显性失败：若静默
            // 降级到 Client::new() 会无声丢掉 redirect(Policy::none) 与
            // connect_timeout，后续请求行为与配置承诺不符且无告警。
            .expect(
                "reqwest ClientBuilder (redirect=none, connect_timeout) must build: \
                 failure means TLS backend/system crypto unavailable at runtime",
            );
        #[cfg(target_arch = "wasm32")]
        let http = reqwest::Client::new();
        Self {
            http,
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
            return Err(status_error(status.as_u16(), &body));
        }
        response
            .json::<T>()
            .await
            .map_err(|error| ApiError::Decode(error.to_string()))
    }

    /// 由 reqwest 错误区分超时与连接失败，走纯函数 `classify_transport`：
    /// native 传真实 `is_connect()`，wasm 端无该分类信号（见下方版本）。
    #[cfg(not(target_arch = "wasm32"))]
    fn transport_error(error: reqwest::Error) -> ApiError {
        classify_transport(error.is_connect(), error.is_timeout(), &error.to_string())
    }

    #[cfg(target_arch = "wasm32")]
    fn transport_error(error: reqwest::Error) -> ApiError {
        // wasm 端 reqwest 无 `is_connect` 分类信号：按约定传 `false`，
        // 保持现有「仅超时二分」语义（is_timeout → Timeout，其余 → Transport）。
        classify_transport(false, error.is_timeout(), &error.to_string())
    }

    async fn send<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, ApiError> {
        self.send_with_timeout(request, REQUEST_TIMEOUT).await
    }

    /// 带显式超时的发送：login/me 用 `AUTH_TIMEOUT`，其余走 `send` 的全局值。
    async fn send_with_timeout<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
        timeout: Duration,
    ) -> Result<T, ApiError> {
        let response = self
            .authorize(request)
            .timeout(timeout)
            .send()
            .await
            .map_err(Self::transport_error)?;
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
            .map_err(Self::transport_error)?;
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

    /// 登录并返回令牌与用户信息。用 `AUTH_TIMEOUT`：服务端 PBKDF2 校验
    /// 在高负载下可达数秒，5s 全局超时会把成功登录误报为连不上。
    pub async fn login(&self, request: &LoginRequest) -> Result<LoginResponse, ApiError> {
        self.send_with_timeout(
            self.http
                .post(self.config.endpoint("api/auth/login"))
                .json(request),
            AUTH_TIMEOUT,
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
            .map_err(Self::transport_error)?;
        Self::decode_empty(response).await
    }

    /// 查询当前登录用户。会话恢复走 `me()`，同样用 `AUTH_TIMEOUT`
    /// 避免 token 校验排队时被误判为未登录。
    pub async fn me(&self) -> Result<User, ApiError> {
        self.send_with_timeout(
            self.http.get(self.config.endpoint("api/auth/me")),
            AUTH_TIMEOUT,
        )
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
            .map_err(Self::transport_error)?;
        Self::decode_empty(response).await
    }

    /// 解码无响应体（204）的结果，非成功状态映射为 `ApiError`。
    async fn decode_empty(response: reqwest::Response) -> Result<(), ApiError> {
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let body = response.text().await.unwrap_or_default();
        Err(status_error(status.as_u16(), &body))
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
            .map_err(Self::transport_error)?;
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

    fn status_error_of(status: u16) -> ApiError {
        ApiError::Status {
            status,
            code: None,
            message: String::new(),
        }
    }

    #[test]
    fn status_classification_covers_server_codes() {
        assert!(status_error_of(401).is_unauthorized());
        assert!(status_error_of(403).is_forbidden());
        assert!(status_error_of(400).is_bad_request());
        assert!(status_error_of(404).is_not_found());
        assert!(status_error_of(405).is_method_not_allowed());
        assert!(status_error_of(409).is_conflict());
        assert!(status_error_of(500).is_server_error());
        assert!(status_error_of(302).is_redirect());
        assert!(!status_error_of(200).is_redirect());
        assert!(!status_error_of(404).is_forbidden());
        assert_eq!(status_error_of(404).status_code(), Some(404));
        assert_eq!(ApiError::Transport("x".into()).status_code(), None);
        assert_eq!(ApiError::Decode("x".into()).status_code(), None);
    }

    #[test]
    fn retryable_only_for_transient_failures() {
        assert!(ApiError::Transport("offline".into()).is_retryable());
        assert!(status_error_of(429).is_retryable());
        assert!(status_error_of(502).is_retryable());
        assert!(status_error_of(503).is_retryable());
        assert!(status_error_of(504).is_retryable());
        assert!(!status_error_of(500).is_retryable());
        assert!(!status_error_of(404).is_retryable());
        assert!(!ApiError::Decode("bad json".into()).is_retryable());
    }

    #[test]
    fn status_error_parses_envelope() {
        let error = status_error(
            409,
            r#"{"error":{"code":"conflict","message":"username exists"}}"#,
        );
        assert_eq!(
            error,
            ApiError::Status {
                status: 409,
                code: Some("conflict".into()),
                message: "username exists".into(),
            }
        );
        assert!(error.is_conflict());
    }

    #[test]
    fn status_error_falls_back_without_envelope() {
        // axum 提取器拒绝是纯文本响应：默认 code 按状态码回退，message 用 body。
        let error = status_error(400, "Failed to deserialize the JSON body");
        assert_eq!(
            error,
            ApiError::Status {
                status: 400,
                code: Some("validation_error".into()),
                message: "Failed to deserialize the JSON body".into(),
            }
        );
        assert!(error.is_bad_request());
    }

    #[test]
    fn status_error_empty_body_uses_status_text_and_truncates_long_body() {
        let error = status_error(502, "");
        assert_eq!(
            error,
            ApiError::Status {
                status: 502,
                code: Some("http_error".into()),
                message: "HTTP 502 Bad Gateway".into(),
            }
        );
        assert!(error.is_retryable());

        let long_body = "x".repeat(500);
        let error = status_error(500, &long_body);
        assert_eq!(error.status_code(), Some(500));
        match &error {
            ApiError::Status { message, .. } => {
                assert_eq!(message.chars().count(), 203);
                assert!(message.ends_with("..."));
            }
            other => panic!("expected Status, got {other:?}"),
        }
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

    #[test]
    fn classify_transport_table_exact() {
        // 表驱动：(is_connect, is_timeout) 四行逐一精确断言变体与 Display。
        // Display 前缀：Transport = "connection failed: "，Timeout = "request timed out: "。
        let cases: [(bool, bool, ApiError, &str, bool, bool); 4] = [
            (
                true,
                true,
                ApiError::Transport("msg".into()),
                "connection failed: msg",
                true,
                false,
            ),
            (
                true,
                false,
                ApiError::Transport("msg".into()),
                "connection failed: msg",
                true,
                false,
            ),
            (
                false,
                true,
                ApiError::Timeout("msg".into()),
                "request timed out: msg",
                false,
                true,
            ),
            (
                false,
                false,
                ApiError::Transport("msg".into()),
                "connection failed: msg",
                true,
                false,
            ),
        ];
        for (is_connect, is_timeout, expected, display, want_transport, want_timeout) in cases {
            let got = classify_transport(is_connect, is_timeout, "msg");
            assert_eq!(
                got, expected,
                "is_connect={is_connect} is_timeout={is_timeout}"
            );
            assert_eq!(
                got.to_string(),
                display,
                "is_connect={is_connect} is_timeout={is_timeout}"
            );
            assert_eq!(
                got.is_transport(),
                want_transport,
                "is_connect={is_connect} is_timeout={is_timeout}"
            );
            assert_eq!(
                got.is_timeout(),
                want_timeout,
                "is_connect={is_connect} is_timeout={is_timeout}"
            );
            assert!(got.is_connect_failure());
            assert!(got.is_retryable());
        }
        // 空消息前缀同样精确（不吞消息、不加额外文案）。
        assert_eq!(
            classify_transport(true, true, "").to_string(),
            "connection failed: "
        );
        assert_eq!(
            classify_transport(false, true, "").to_string(),
            "request timed out: "
        );
    }

    #[test]
    fn timeout_is_distinct_from_transport() {
        let timeout = ApiError::Timeout("operation timed out".into());
        assert!(timeout.is_timeout());
        assert!(timeout.is_connect_failure());
        assert!(!timeout.is_transport());
        assert!(timeout.is_retryable());
        assert_eq!(timeout.status_code(), None);
        assert_eq!(
            timeout.to_string(),
            "request timed out: operation timed out"
        );

        let transport = ApiError::Transport("offline".into());
        assert!(!transport.is_timeout());
        assert!(transport.is_connect_failure());
        assert!(transport.is_retryable());
    }

    #[test]
    fn auth_timeout_exceeds_global_timeout() {
        assert!(AUTH_TIMEOUT > REQUEST_TIMEOUT);
        assert_eq!(AUTH_TIMEOUT, Duration::from_secs(30));
    }

    // 回归：HttpApiClient::new 的 builder 配置（redirect=Policy::none +
    // connect_timeout）必须真实生效。builder 失败改为 expect 显性失败后，
    // 该路径在正常环境不可单测触发：失败只发生在 TLS 后端/系统证书初始化
    // 不可用时，无注入点可强制 ClientBuilder::build() 失败，故不假装覆盖
    // expect 分支；此处覆盖成功路径的配置语义——若有人把 new() 改回默认
    // Client（跟随重定向/无 connect_timeout），redirect 用例会红。
    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn native_client_does_not_follow_redirect() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let hits = std::sync::Arc::new(AtomicUsize::new(0));
        let server_hits = hits.clone();
        let server = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                server_hits.fetch_add(1, Ordering::SeqCst);
                let mut buf = vec![0u8; 4096];
                let _ = socket.read(&mut buf).await;
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 302 Found\r\nlocation: /api/services\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                    )
                    .await;
                let _ = socket.flush().await;
            }
        });

        let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")));
        let error = client.list_services(None, 1, 0).await.unwrap_err();
        assert_eq!(error.status_code(), Some(302), "got {error:?}");
        assert!(error.is_redirect(), "got {error:?}");
        // Policy::none：302 不被跟随，服务器只应收到一次请求。
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        server.abort();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn native_client_connect_refused_classifies_as_transport() {
        // 取一个空闲端口后立即释放，连接必被拒绝：须归 Transport 而非 Timeout，
        // 与 connect_timeout 下 is_connect 的分类语义一致。
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")));
        let error = client.list_services(None, 1, 0).await.unwrap_err();
        assert!(error.is_transport(), "got {error:?}");
        assert!(!error.is_timeout(), "got {error:?}");
    }

    #[test]
    fn endpoint_strips_all_leading_and_trailing_slashes() {
        // base 端多个尾随斜杠与 path 端多个前导斜杠均应被归一化，不产生 `//`
        let config = ApiConfig::new("  http://example.com///  ");
        assert_eq!(config.base_url(), "http://example.com");
        assert_eq!(
            config.endpoint("///api/services"),
            "http://example.com/api/services"
        );
        assert_eq!(config.endpoint("/"), "http://example.com");
        assert_eq!(config.endpoint("///"), "http://example.com");
        // query 透传不改写
        assert_eq!(
            config.endpoint("api/services?limit=1&offset=0"),
            "http://example.com/api/services?limit=1&offset=0"
        );
    }

    #[test]
    fn config_slashes_only_falls_back_to_default() {
        assert_eq!(ApiConfig::new("///").base_url(), DEFAULT_API_BASE_URL);
        assert_eq!(ApiConfig::new("").base_url(), DEFAULT_API_BASE_URL);
        assert_eq!(
            ApiConfig::default().endpoint("api/x"),
            format!("{DEFAULT_API_BASE_URL}/api/x")
        );
    }

    #[test]
    fn status_error_envelope_fields_truncated_and_bad_envelope_fallback() {
        // 信封 code/message 超长同样按 200 字符截断 + "..."（按 char 计）
        let long = "a".repeat(250);
        let body = format!(r#"{{"error":{{"code":"{long}","message":"{long}"}}}}"#);
        let err = status_error(503, &body);
        match &err {
            ApiError::Status {
                status,
                code,
                message,
            } => {
                assert_eq!(*status, 503);
                assert_eq!(code.as_deref().unwrap().chars().count(), 203);
                assert!(code.as_deref().unwrap().ends_with("..."));
                assert_eq!(message.chars().count(), 203);
            }
            other => panic!("expected Status, got {other:?}"),
        }
        assert!(err.is_retryable());
        // 缺 message 字段的伪信封解析失败 -> 走默认 code + body 文本回退
        let err = status_error(404, r#"{"error":{"code":"x"}}"#);
        assert_eq!(
            err,
            ApiError::Status {
                status: 404,
                code: Some("not_found".into()),
                message: r#"{"error":{"code":"x"}}"#.into(),
            }
        );
        // 空白 body 等同空 body -> 状态文本
        assert_eq!(
            status_error(418, "  \n "),
            ApiError::Status {
                status: 418,
                code: Some("http_error".into()),
                message: "HTTP 418".into(),
            }
        );
    }

    #[test]
    fn default_code_and_status_text_exact_mapping() {
        for (status, code, text) in [
            (400, "validation_error", "HTTP 400 Bad Request"),
            (401, "unauthorized", "HTTP 401 Unauthorized"),
            (403, "forbidden", "HTTP 403 Forbidden"),
            (404, "not_found", "HTTP 404 Not Found"),
            (405, "method_not_allowed", "HTTP 405 Method Not Allowed"),
            (409, "conflict", "HTTP 409 Conflict"),
            (500, "internal_error", "HTTP 500 Internal Server Error"),
            (429, "http_error", "HTTP 429 Too Many Requests"),
            (503, "http_error", "HTTP 503 Service Unavailable"),
        ] {
            assert_eq!(default_code(status), code, "status {status}");
            assert_eq!(status_text(status), text, "status {status}");
        }
    }

    #[test]
    fn classification_and_display_boundaries_precise() {
        // server_error 仅 500..=599；redirect 仅 300..=399
        assert!(!status_error_of(499).is_server_error());
        assert!(status_error_of(500).is_server_error());
        assert!(status_error_of(599).is_server_error());
        assert!(!status_error_of(600).is_server_error());
        assert!(!status_error_of(299).is_redirect());
        assert!(status_error_of(300).is_redirect());
        assert!(status_error_of(399).is_redirect());
        assert!(!status_error_of(400).is_redirect());
        // retryable 的 5xx 仅 502/503/504，501/500 不重试
        assert!(!status_error_of(501).is_retryable());
        // Display 精确格式
        assert_eq!(
            ApiError::Status {
                status: 404,
                code: Some("not_found".into()),
                message: "gone".into()
            }
            .to_string(),
            "server returned HTTP 404 (Some(\"not_found\")): gone"
        );
        assert_eq!(
            ApiError::Decode("bad".into()).to_string(),
            "invalid response: bad"
        );
        // truncate 按 char 数而非字节数，多字节字符不被切半
        let uni = "\u{4e2d}".repeat(201);
        let out = truncate(&uni, 200);
        assert_eq!(out.chars().count(), 203);
        assert!(out.ends_with("..."));
        assert_eq!(truncate("abc", 3), "abc");
    }

    fn json_string<T: Serialize>(value: &T) -> Option<String> {
        serde_json::to_string(value).ok()
    }

    #[test]
    fn status_error_envelope_edge_shapes_exact() {
        // Extra fields are ignored by serde: envelope still wins.
        assert_eq!(
            status_error(
                401,
                r#"{"error":{"code":"unauthorized","message":"no","trace_id":"t-1"},"extra":1}"#
            ),
            ApiError::Status {
                status: 401,
                code: Some("unauthorized".into()),
                message: "no".into(),
            }
        );
        // Empty code/message in a well-formed envelope are preserved verbatim.
        assert_eq!(
            status_error(400, r#"{"error":{"code":"","message":""}}"#),
            ApiError::Status {
                status: 400,
                code: Some(String::new()),
                message: String::new(),
            }
        );
        // Wrong-typed / null envelope fields fail parsing -> raw-body fallback.
        for body in [
            r#"{"error":{"code":401,"message":"no"}}"#,
            r#"{"error":{"code":null,"message":"no"}}"#,
            r#"{"error":null}"#,
            r#"{"error":"boom"}"#,
            "[]",
            "null",
            "{not json",
        ] {
            assert_eq!(
                status_error(401, body),
                ApiError::Status {
                    status: 401,
                    code: Some("unauthorized".into()),
                    message: body.into(),
                },
                "body={body}"
            );
        }
    }

    #[test]
    fn status_error_unmapped_codes_and_truncate_boundaries_exact() {
        for (status, text) in [
            (301, "HTTP 301"),
            (418, "HTTP 418"),
            (422, "HTTP 422"),
            (504, "HTTP 504 Gateway Timeout"),
            (503, "HTTP 503 Service Unavailable"),
            (429, "HTTP 429 Too Many Requests"),
        ] {
            assert_eq!(
                status_error(status, "  "),
                ApiError::Status {
                    status,
                    code: Some("http_error".into()),
                    message: text.into(),
                }
            );
        }
        // Exactly at the limit: no ellipsis. One char over: limit + "...".
        assert_eq!(truncate(&"a".repeat(200), 200), "a".repeat(200));
        assert_eq!(
            truncate(&"a".repeat(201), 200),
            format!("{}...", "a".repeat(200))
        );
        assert_eq!(truncate("", 200), "");
        // Non-envelope body is trimmed before use.
        assert_eq!(
            status_error(500, "  oops  "),
            ApiError::Status {
                status: 500,
                code: Some("internal_error".into()),
                message: "oops".into(),
            }
        );
    }

    #[test]
    fn error_display_and_classification_all_variants_exact() {
        assert_eq!(
            ApiError::Status {
                status: 503,
                code: None,
                message: "down".into()
            }
            .to_string(),
            "server returned HTTP 503 (None): down"
        );
        assert_eq!(
            ApiError::Transport(String::new()).to_string(),
            "connection failed: "
        );
        assert_eq!(
            ApiError::Timeout(String::new()).to_string(),
            "request timed out: "
        );
        assert_eq!(
            ApiError::Decode(String::new()).to_string(),
            "invalid response: "
        );
        // Non-Status variants: no status-specific predicates fire.
        for err in [
            ApiError::Transport("x".into()),
            ApiError::Timeout("x".into()),
            ApiError::Decode("x".into()),
        ] {
            assert_eq!(err.status_code(), None);
            assert!(!err.is_unauthorized());
            assert!(!err.is_forbidden());
            assert!(!err.is_bad_request());
            assert!(!err.is_not_found());
            assert!(!err.is_method_not_allowed());
            assert!(!err.is_conflict());
            assert!(!err.is_redirect());
            assert!(!err.is_server_error());
        }
        assert!(!ApiError::Decode("x".into()).is_connect_failure());
        assert!(!ApiError::Decode("x".into()).is_transport());
        assert!(!ApiError::Decode("x".into()).is_timeout());
        assert!(ApiError::Transport("x".into()).is_connect_failure());
        assert!(ApiError::Timeout("x".into()).is_connect_failure());
        assert!(!status_error_of(503).is_connect_failure());
    }

    #[test]
    fn config_and_endpoint_edge_cases_exact() {
        assert_eq!(ApiConfig::new("/").base_url(), DEFAULT_API_BASE_URL);
        assert_eq!(ApiConfig::new("//").base_url(), DEFAULT_API_BASE_URL);
        assert_eq!(
            ApiConfig::new("\t http://h:9/v1/ \n").base_url(),
            "http://h:9/v1"
        );
        let config = ApiConfig::new("http://h:9/v1/");
        assert_eq!(config.endpoint("api/x"), "http://h:9/v1/api/x");
        // Internal double slashes in the path are preserved (only leading ones strip).
        assert_eq!(
            config.endpoint("api//services"),
            "http://h:9/v1/api//services"
        );
        // Whitespace-only path is not empty before joining: pin current shape.
        assert_eq!(config.endpoint(" "), "http://h:9/v1/ ");
        // Nested path and fragment-like suffix pass through untouched.
        assert_eq!(
            config.endpoint("a/b?x=1#frag"),
            "http://h:9/v1/a/b?x=1#frag"
        );
    }

    #[test]
    fn with_token_replaces_clears_and_preserves_inner_content() {
        let client = HttpApiClient::new(ApiConfig::new("http://example.com"));
        let client = client.with_token("first");
        assert_eq!(client.token(), Some("first"));
        let client = client.with_token(" second token ");
        assert_eq!(client.token(), Some("second token"));
        // Empty/whitespace token clears a previously set token.
        let client = client.with_token("   ");
        assert_eq!(client.token(), None);
        let client = client.with_token("\ttok\n");
        assert_eq!(client.token(), Some("tok"));
    }

    #[test]
    fn authorize_header_exact_and_absent_without_token() {
        let plain = HttpApiClient::new(ApiConfig::new("http://example.com"));
        let built = plain
            .authorize(plain.http.get(plain.config.endpoint("api/auth/me")))
            .build();
        match built {
            Ok(request) => {
                assert_eq!(request.method(), reqwest::Method::GET);
                assert_eq!(request.url().as_str(), "http://example.com/api/auth/me");
                assert!(!request
                    .headers()
                    .contains_key(reqwest::header::AUTHORIZATION));
            }
            Err(error) => panic!("build failed: {error}"),
        }
        let authed = plain.with_token("tok-9");
        let built = authed
            .authorize(authed.http.get(authed.config.endpoint("api/auth/me")))
            .build();
        match built {
            Ok(request) => {
                let header = request.headers().get(reqwest::header::AUTHORIZATION);
                match header.map(|v| v.to_str()) {
                    Some(Ok(value)) => assert_eq!(value, "Bearer tok-9"),
                    other => panic!("authorization header: {other:?}"),
                }
                assert_eq!(
                    request
                        .headers()
                        .get_all(reqwest::header::AUTHORIZATION)
                        .iter()
                        .count(),
                    1
                );
            }
            Err(error) => panic!("build failed: {error}"),
        }
    }

    #[test]
    fn request_serialization_shapes_exact() {
        assert_eq!(
            json_string(&LoginRequest {
                username: "alice".into(),
                password: "secret".into()
            })
            .as_deref(),
            Some(r#"{"username":"alice","password":"secret"}"#)
        );
        assert_eq!(
            json_string(&LoginRequest {
                username: String::new(),
                password: String::new()
            })
            .as_deref(),
            Some(r#"{"username":"","password":""}"#)
        );
        assert_eq!(
            json_string(&CreateUserRequest {
                username: "bob".into(),
                password: "pw".into(),
                role: shared_types::Role::Admin,
            })
            .as_deref(),
            Some(r#"{"username":"bob","password":"pw","role":"admin"}"#)
        );
        assert_eq!(
            json_string(&CreateTicketRequest {
                service_id: "svc-1".into(),
                payload: "help".into()
            })
            .as_deref(),
            Some(r#"{"service_id":"svc-1","payload":"help"}"#)
        );
        for (status, expected) in [
            (TicketStatus::Open, r#"{"status":"open"}"#),
            (TicketStatus::InProgress, r#"{"status":"in_progress"}"#),
            (TicketStatus::Resolved, r#"{"status":"resolved"}"#),
            (TicketStatus::Closed, r#"{"status":"closed"}"#),
        ] {
            assert_eq!(
                json_string(&UpdateTicketStatusRequest { status }).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn response_deserialization_malformed_and_lenient_shapes() {
        // Malformed / empty / wrong-shape payloads are decode errors, not defaults.
        for body in [
            "",
            "null",
            "[]",
            "{not json",
            r#"{"items":null,"total":0,"limit":1,"offset":0}"#,
            r#"{"items":[],"total":"0","limit":1,"offset":0}"#,
            r#"{"items":[],"total":0,"limit":1}"#, // missing offset
            r#"{"items":[{"id":"s"}],"total":1,"limit":1,"offset":0}"#, // incomplete item
        ] {
            assert!(
                serde_json::from_str::<Page<ServiceItem>>(body).is_err(),
                "body={body}"
            );
        }
        assert!(serde_json::from_str::<LoginResponse>(
            r#"{"token":"t","user":{"id":"1","username":"a","role":"viewer","created_at":"c"}}"#
        )
        .is_err());
        assert!(serde_json::from_str::<User>(
            r#"{"id":"1","username":"a","role":"bogus","created_at":"c"}"#
        )
        .is_err());
        assert!(serde_json::from_str::<User>(
            r#"{"id":"1","username":"a","role":"Admin","created_at":"c"}"#
        )
        .is_err());
        // Unknown extra fields are tolerated; exact value is preserved.
        match serde_json::from_str::<Page<ServiceItem>>(
            r#"{"items":[],"total":0,"limit":50,"offset":0,"unknown":[1,2]}"#,
        ) {
            Ok(page) => assert_eq!(
                page,
                Page {
                    items: vec![],
                    total: 0,
                    limit: 50,
                    offset: 0
                }
            ),
            Err(error) => panic!("parse failed: {error}"),
        }
        match serde_json::from_str::<User>(
            r#"{"id":"1","username":"a","role":"operator","created_at":"c","extra":true}"#,
        ) {
            Ok(user) => assert_eq!(
                user,
                User {
                    id: "1".into(),
                    username: "a".into(),
                    role: shared_types::Role::Operator,
                    created_at: "c".into()
                }
            ),
            Err(error) => panic!("parse failed: {error}"),
        }
    }

    async fn serve_once(
        response: &'static str,
    ) -> Option<(u16, tokio::sync::oneshot::Receiver<String>)> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = match tokio::net::TcpListener::bind("127.0.0.1:0").await {
            Ok(listener) => listener,
            Err(_) => return None,
        };
        let port = listener.local_addr().ok()?.port();
        let (sender, receiver) = tokio::sync::oneshot::channel::<String>();
        tokio::spawn(async move {
            let accepted = listener.accept().await;
            let (mut socket, _) = match accepted {
                Ok(pair) => pair,
                Err(_) => return,
            };
            let mut raw: Vec<u8> = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                match socket.read(&mut chunk).await {
                    Ok(0) | Err(_) => break,
                    Ok(count) => {
                        raw.extend_from_slice(&chunk[..count]);
                        let text = String::from_utf8_lossy(&raw).into_owned();
                        if let Some(header_end) = text.find("\r\n\r\n") {
                            let content_length = text
                                .to_ascii_lowercase()
                                .split("content-length:")
                                .nth(1)
                                .and_then(|rest| rest.trim_start().split("\r\n").next())
                                .and_then(|num| num.trim().parse::<usize>().ok())
                                .unwrap_or(0);
                            if raw.len() >= header_end + 4 + content_length {
                                break;
                            }
                        }
                    }
                }
            }
            let _ = sender.send(String::from_utf8_lossy(&raw).into_owned());
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.flush().await;
        });
        Some((port, receiver))
    }

    async fn captured_request(receiver: tokio::sync::oneshot::Receiver<String>) -> Option<String> {
        match tokio::time::timeout(Duration::from_secs(5), receiver).await {
            Ok(Ok(text)) => Some(text),
            _ => None,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn login_wire_shape_and_response_exact() {
        let response = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 151\r\nconnection: close\r\n\r\n{\"token\":\"tok-1\",\"user\":{\"id\":\"u-1\",\"username\":\"alice\",\"role\":\"admin\",\"created_at\":\"2026-01-01T00:00:00.000Z\"},\"expires_at\":\"2026-01-02T00:00:00.000Z\"}";
        // Content-Length above is only a hint for the capture loop; reqwest reads to close.
        match serve_once(response).await {
            Some((port, receiver)) => {
                let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")));
                let result = client
                    .login(&LoginRequest {
                        username: "alice".into(),
                        password: "secret".into(),
                    })
                    .await;
                match result {
                    Ok(login) => {
                        assert_eq!(login.token, "tok-1");
                        assert_eq!(login.user.username, "alice");
                        assert_eq!(login.user.role, shared_types::Role::Admin);
                        assert_eq!(login.expires_at, "2026-01-02T00:00:00.000Z");
                    }
                    Err(error) => panic!("login failed: {error:?}"),
                }
                match captured_request(receiver).await {
                    Some(raw) => {
                        assert!(
                            raw.starts_with("POST /api/auth/login HTTP/1.1"),
                            "raw={raw}"
                        );
                        assert!(
                            !raw.to_ascii_lowercase().contains("authorization:"),
                            "raw={raw}"
                        );
                        assert!(
                            raw.ends_with(r#"{"username":"alice","password":"secret"}"#),
                            "raw={raw}"
                        );
                    }
                    None => panic!("server captured no request"),
                }
            }
            None => panic!("server bind failed"),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn me_sends_bearer_and_maps_401_envelope_exactly() {
        let response = "HTTP/1.1 401 Unauthorized\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{\"error\":{\"code\":\"unauthorized\",\"message\":\"bad token\"}}";
        match serve_once(response).await {
            Some((port, receiver)) => {
                let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")))
                    .with_token("tok-9");
                let result = client.me().await;
                match result {
                    Err(error) => assert_eq!(
                        error,
                        ApiError::Status {
                            status: 401,
                            code: Some("unauthorized".into()),
                            message: "bad token".into()
                        }
                    ),
                    Ok(_) => panic!("expected 401 error"),
                }
                match captured_request(receiver).await {
                    Some(raw) => {
                        assert!(raw.starts_with("GET /api/auth/me HTTP/1.1"), "raw={raw}");
                        assert!(
                            raw.to_ascii_lowercase()
                                .contains("authorization: bearer tok-9\r\n"),
                            "raw={raw}"
                        );
                    }
                    None => panic!("server captured no request"),
                }
            }
            None => panic!("server bind failed"),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn malformed_and_empty_success_bodies_map_to_decode() {
        for body in ["not json", "", "null", "{}"] {
            let owned = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            // Leak is test-only and bounded (4 tiny responses); keeps serve_once &'static.
            let response: &'static str = Box::leak(owned.into_boxed_str());
            match serve_once(response).await {
                Some((port, _receiver)) => {
                    let client =
                        HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")));
                    match client.list_services(None, 1, 0).await {
                        Err(error) => {
                            assert!(
                                matches!(error, ApiError::Decode(_)),
                                "body={body:?} error={error:?}"
                            );
                            assert_eq!(error.status_code(), None);
                            assert!(!error.is_connect_failure());
                            assert!(error.to_string().starts_with("invalid response: "));
                        }
                        Ok(_) => panic!("expected Decode for body={body:?}"),
                    }
                }
                None => panic!("server bind failed"),
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn create_user_non_201_maps_to_status_with_none_code() {
        let response = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n{\"id\":\"u-2\",\"username\":\"bob\",\"role\":\"viewer\",\"created_at\":\"2026-01-01T00:00:00.000Z\"}";
        match serve_once(response).await {
            Some((port, receiver)) => {
                let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")))
                    .with_token("adm");
                let request = CreateUserRequest {
                    username: "bob".into(),
                    password: "pw".into(),
                    role: shared_types::Role::Viewer,
                };
                match client.create_user(&request).await {
                    Err(error) => assert_eq!(
                        error,
                        ApiError::Status {
                            status: 200,
                            code: None,
                            message: "expected 201 Created, got 200 OK".into()
                        }
                    ),
                    Ok(_) => panic!("expected non-201 Status error"),
                }
                match captured_request(receiver).await {
                    Some(raw) => assert!(
                        raw.ends_with(r#"{"username":"bob","password":"pw","role":"viewer"}"#),
                        "raw={raw}"
                    ),
                    None => panic!("server captured no request"),
                }
            }
            None => panic!("server bind failed"),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn delete_user_204_ok_and_id_percent_encoded() {
        let response = "HTTP/1.1 204 No Content\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
        match serve_once(response).await {
            Some((port, receiver)) => {
                let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")))
                    .with_token("adm");
                match client.delete_user("a/b c").await {
                    Ok(()) => {}
                    Err(error) => panic!("delete failed: {error:?}"),
                }
                match captured_request(receiver).await {
                    Some(raw) => {
                        assert!(
                            raw.starts_with("DELETE /api/users/a%2Fb%20c HTTP/1.1"),
                            "raw={raw}"
                        );
                        assert!(
                            raw.to_ascii_lowercase()
                                .contains("authorization: bearer adm\r\n"),
                            "raw={raw}"
                        );
                    }
                    None => panic!("server captured no request"),
                }
            }
            None => panic!("server bind failed"),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[tokio::test]
    async fn sync_count_wire_shape_and_bare_number_response() {
        let response = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 1\r\nconnection: close\r\n\r\n7";
        match serve_once(response).await {
            Some((port, receiver)) => {
                let client = HttpApiClient::new(ApiConfig::new(format!("http://127.0.0.1:{port}")));
                match client.sync_count(3).await {
                    Ok(count) => assert_eq!(count, 7),
                    Err(error) => panic!("sync_count failed: {error:?}"),
                }
                match captured_request(receiver).await {
                    Some(raw) => {
                        assert!(
                            raw.starts_with("POST /api/workspace/sync HTTP/1.1"),
                            "raw={raw}"
                        );
                        assert!(raw.ends_with(r#"{"instances":3}"#), "raw={raw}");
                    }
                    None => panic!("server captured no request"),
                }
            }
            None => panic!("server bind failed"),
        }
    }
}
