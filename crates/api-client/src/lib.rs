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
mod tests;
