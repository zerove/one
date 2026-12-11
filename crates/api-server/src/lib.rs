use axum::{
    extract::{
        rejection::{JsonRejection, QueryRejection},
        Path, Query, Request, State,
    },
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use core_engine::{CoreEngine, EngineError};
use percent_encoding::{utf8_percent_encode, CONTROLS};
use serde::{Deserialize, Serialize};
use shared_types::{
    CreateTicketRequest, CreateUserRequest, GenericResource, LoginRequest, Page, ServiceItem,
    ServiceTicket, TicketStatus, UpdateTicketStatusRequest, UpsertResourceRequest, User,
};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

const DEFAULT_CORS_ORIGINS: &str =
    "http://localhost:8080,http://127.0.0.1:8080,http://localhost:3000,http://127.0.0.1:3000";
const LOCATION_SEGMENT: &percent_encoding::AsciiSet = &CONTROLS
    .add(b'/')
    .add(b' ')
    .add(b'"')
    .add(b'<')
    .add(b'>')
    .add(b'`')
    .add(b'?')
    .add(b'#');

/// 鉴权配置。
#[derive(Clone, Debug)]
pub struct AuthConfig {
    /// 是否启用鉴权。`enabled == true` 时除 `/health` 与 `POST /api/auth/login`
    /// 外所有路由要求 `Authorization: Bearer <token>`；`enabled == false` 全部放行。
    pub enabled: bool,
}

impl Default for AuthConfig {
    /// 默认 `enabled = env AUTH_ENABLED != "0"`。
    fn default() -> Self {
        let enabled = std::env::var("AUTH_ENABLED")
            .map(|value| value != "0")
            .unwrap_or(true);
        Self { enabled }
    }
}

#[derive(Clone)]
pub struct AppState {
    engine: Arc<Mutex<CoreEngine>>,
    auth: AuthConfig,
}

impl AppState {
    /// 等价 `enabled = true`。
    pub fn new(engine: CoreEngine) -> Self {
        Self::with_auth(engine, AuthConfig { enabled: true })
    }

    /// 指定鉴权配置。
    pub fn with_auth(engine: CoreEngine, auth: AuthConfig) -> Self {
        Self {
            engine: Arc::new(Mutex::new(engine)),
            auth,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ServiceParams {
    pub category: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct TicketParams {
    pub service_id: Option<String>,
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct ResourceParams {
    pub kind: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{message}")]
    Client {
        status: StatusCode,
        code: &'static str,
        message: String,
    },
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("internal task error: {0}")]
    Task(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
}

impl ApiError {
    fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::Client {
            status: StatusCode::BAD_REQUEST,
            code,
            message: message.into(),
        }
    }

    fn invalid_ticket_status(status: &str) -> Self {
        Self::bad_request(
            "invalid_ticket_status",
            format!(
                "invalid ticket status: {status}; expected open, in_progress, resolved, closed"
            ),
        )
    }

    fn route_not_found() -> Self {
        Self::Client {
            status: StatusCode::NOT_FOUND,
            code: "not_found",
            message: "route not found".into(),
        }
    }

    fn method_not_allowed() -> Self {
        Self::Client {
            status: StatusCode::METHOD_NOT_ALLOWED,
            code: "method_not_allowed",
            message: "method not allowed".into(),
        }
    }

    fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized(message.into())
    }

    fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl ErrorBody {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            error: ErrorDetail {
                code,
                message: message.into(),
            },
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            ApiError::Client {
                status,
                code,
                message,
            } => (status, code, message),
            ApiError::Engine(EngineError::Validation(message)) => {
                (StatusCode::BAD_REQUEST, "validation_error", message)
            }
            ApiError::Engine(EngineError::NotFound(message)) => {
                (StatusCode::NOT_FOUND, "not_found", message)
            }
            ApiError::Engine(EngineError::Conflict(message)) => {
                (StatusCode::CONFLICT, "conflict", message)
            }
            ApiError::Engine(EngineError::Unauthorized(message))
            | ApiError::Unauthorized(message) => {
                (StatusCode::UNAUTHORIZED, "unauthorized", message)
            }
            ApiError::Engine(EngineError::Forbidden(message)) | ApiError::Forbidden(message) => {
                (StatusCode::FORBIDDEN, "forbidden", message)
            }
            other => {
                tracing::error!(error = %other, "request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "internal server error".to_string(),
                )
            }
        };

        (status, Json(ErrorBody::new(code, message))).into_response()
    }
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/workspace/sync", post(sync_count))
        .route("/api/services", get(list_services).post(register_service))
        .route("/api/services/{service_id}", get(get_service))
        .route("/api/tickets", get(list_tickets).post(create_ticket))
        .route(
            "/api/tickets/{ticket_id}",
            get(get_ticket).patch(update_ticket),
        )
        .route("/api/resources", get(list_resources).post(upsert_resource))
        .route(
            "/api/resources/{resource_id}",
            get(get_resource).delete(delete_resource),
        )
        // 认证
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(me))
        // 用户管理（需 can_manage_users）
        .route("/api/users", get(list_users).post(create_user))
        .route("/api/users/{user_id}", delete(delete_user))
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(TraceLayer::new_for_http())
        .layer(cors_layer())
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn route_not_found() -> ApiError {
    ApiError::route_not_found()
}

async fn method_not_allowed() -> ApiError {
    ApiError::method_not_allowed()
}

#[derive(Debug, Deserialize)]
pub struct SyncCountRequest {
    pub instances: u32,
}

async fn sync_count(
    State(state): State<AppState>,
    payload: Result<Json<SyncCountRequest>, JsonRejection>,
) -> Result<Json<u32>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let instances = request.instances;
    let synced = run_blocking(state, move |engine| engine.sync_count(instances)).await?;
    Ok(Json(synced))
}

async fn list_services(
    State(state): State<AppState>,
    query: Result<Query<ServiceParams>, QueryRejection>,
) -> Result<Json<Page<ServiceItem>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let page = run_blocking(state, move |engine| {
        engine.get_services(params.category.as_deref(), params.limit, params.offset)
    })
    .await?;
    Ok(Json(page))
}

async fn register_service(
    State(state): State<AppState>,
    payload: Result<Json<ServiceItem>, JsonRejection>,
) -> Result<(StatusCode, HeaderMap, Json<ServiceItem>), ApiError> {
    let Json(item) = payload.map_err(json_rejection)?;
    let item_to_store = item.clone();
    let created =
        run_blocking(state, move |engine| engine.register_service(&item_to_store)).await?;

    let mut headers = HeaderMap::new();
    if created {
        let location = format!(
            "/api/services/{}",
            utf8_percent_encode(&item.id, LOCATION_SEGMENT)
        );
        if let Ok(value) = HeaderValue::from_str(&location) {
            headers.insert(header::LOCATION, value);
        }
    }

    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, headers, Json(item)))
}

async fn get_service(
    State(state): State<AppState>,
    Path(service_id): Path<String>,
) -> Result<Json<ServiceItem>, ApiError> {
    let item = run_blocking(state, move |engine| engine.get_service(&service_id)).await?;
    Ok(Json(item))
}

async fn create_ticket(
    State(state): State<AppState>,
    payload: Result<Json<CreateTicketRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ServiceTicket>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let ticket = run_blocking(state, move |engine| engine.create_ticket(&request)).await?;
    Ok((StatusCode::CREATED, Json(ticket)))
}

async fn get_ticket(
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
) -> Result<Json<ServiceTicket>, ApiError> {
    let ticket = run_blocking(state, move |engine| engine.get_ticket(&ticket_id)).await?;
    Ok(Json(ticket))
}

async fn list_tickets(
    State(state): State<AppState>,
    query: Result<Query<TicketParams>, QueryRejection>,
) -> Result<Json<Page<ServiceTicket>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let status = parse_ticket_status(params.status.as_deref())?;
    let page = run_blocking(state, move |engine| {
        engine.list_tickets(
            params.service_id.as_deref(),
            status,
            params.limit,
            params.offset,
        )
    })
    .await?;
    Ok(Json(page))
}

async fn update_ticket(
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
    payload: Result<Json<UpdateTicketStatusRequest>, JsonRejection>,
) -> Result<Json<ServiceTicket>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let ticket = run_blocking(state, move |engine| {
        engine.update_ticket_status(&ticket_id, request.status)
    })
    .await?;
    Ok(Json(ticket))
}

async fn list_resources(
    State(state): State<AppState>,
    query: Result<Query<ResourceParams>, QueryRejection>,
) -> Result<Json<Page<GenericResource>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let page = run_blocking(state, move |engine| {
        engine.list_resources(params.kind.as_deref(), params.limit, params.offset)
    })
    .await?;
    Ok(Json(page))
}

async fn upsert_resource(
    State(state): State<AppState>,
    payload: Result<Json<UpsertResourceRequest>, JsonRejection>,
) -> Result<(StatusCode, HeaderMap, Json<GenericResource>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let request_to_store = request.clone();
    let resource = run_blocking(state, move |engine| {
        engine.upsert_resource(&request_to_store)
    })
    .await?;

    let mut headers = HeaderMap::new();
    let location = format!(
        "/api/resources/{}",
        utf8_percent_encode(&resource.id, LOCATION_SEGMENT)
    );
    if let Ok(value) = HeaderValue::from_str(&location) {
        headers.insert(header::LOCATION, value);
    }

    Ok((StatusCode::OK, headers, Json(resource)))
}

async fn get_resource(
    State(state): State<AppState>,
    Path(resource_id): Path<String>,
) -> Result<Json<GenericResource>, ApiError> {
    let resource = run_blocking(state, move |engine| engine.get_resource(&resource_id)).await?;
    Ok(Json(resource))
}

async fn delete_resource(
    State(state): State<AppState>,
    Path(resource_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    run_blocking(state, move |engine| engine.delete_resource(&resource_id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_ticket_status(value: Option<&str>) -> Result<Option<TicketStatus>, ApiError> {
    value
        .map(|raw| TicketStatus::from_str(raw).map_err(|_| ApiError::invalid_ticket_status(raw)))
        .transpose()
}
fn query_rejection(rejection: QueryRejection) -> ApiError {
    ApiError::bad_request("invalid_query", rejection.body_text())
}

fn json_rejection(rejection: JsonRejection) -> ApiError {
    let status = rejection.status();
    let code = if status == StatusCode::UNSUPPORTED_MEDIA_TYPE {
        "unsupported_media_type"
    } else {
        "invalid_json"
    };
    ApiError::Client {
        status,
        code,
        message: rejection.body_text(),
    }
}

async fn run_blocking<T, F>(state: AppState, operation: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce(&mut CoreEngine) -> Result<T, EngineError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let mut engine = state
            .engine
            .lock()
            .map_err(|_| ApiError::Task("engine mutex poisoned".into()))?;
        operation(&mut engine).map_err(ApiError::from)
    })
    .await
    .map_err(|error| ApiError::Task(error.to_string()))?
}

// ---- 认证中间件 ----

async fn auth_middleware(State(state): State<AppState>, request: Request, next: Next) -> Response {
    // `enabled == false` 时全部放行。
    if !state.auth.enabled {
        return next.run(request).await;
    }

    let method = request.method().clone();
    let path = request.uri().path().to_string();

    // 免鉴权：`/health`、`POST /api/auth/login`。
    if method == Method::GET && path == "/health" {
        return next.run(request).await;
    }
    if method == Method::POST && path == "/api/auth/login" {
        return next.run(request).await;
    }

    // 其余全部要求 `Authorization: Bearer <token>`，缺失/无效 -> 401 `unauthorized`。
    let token = match bearer_token(&request) {
        Some(token) => token,
        None => return ApiError::unauthorized("missing or invalid bearer token").into_response(),
    };

    let user = {
        let token = token.clone();
        match run_blocking(state.clone(), move |engine| engine.authenticate(&token)).await {
            Ok(user) => user,
            Err(_) => return ApiError::unauthorized("invalid or expired token").into_response(),
        }
    };

    // `/api/users` 的 GET/POST/DELETE 要求 `can_manage_users()`。
    if is_users_path(&path) && !user.role.can_manage_users() {
        return ApiError::forbidden("requires admin").into_response();
    }

    // 写操作（POST/PATCH/DELETE）要求 `can_write()`，否则 403 `forbidden`。
    // `/api/auth/logout` 仅要求已认证，不要求写权限（登出不修改业务资源）。
    if is_write_method(&method) && !is_auth_logout_path(&method, &path) && !user.role.can_write() {
        return ApiError::forbidden("requires write permission").into_response();
    }

    next.run(request).await
}

/// 从 `Authorization: Bearer <token>` 头提取 token。
fn bearer_token(request: &Request) -> Option<String> {
    let value = request
        .headers()
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn is_write_method(method: &Method) -> bool {
    matches!(*method, Method::POST | Method::PATCH | Method::DELETE)
}

fn is_users_path(path: &str) -> bool {
    path == "/api/users" || path.starts_with("/api/users/")
}

fn is_auth_logout_path(method: &Method, path: &str) -> bool {
    *method == Method::POST && path == "/api/auth/logout"
}

// ---- 认证 / 用户管理 handlers ----

async fn login(
    State(state): State<AppState>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<shared_types::LoginResponse>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let response = run_blocking(state, move |engine| engine.login(&request)).await?;
    Ok(Json(response))
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    if let Some(token) = bearer_token_header(&headers) {
        run_blocking(state, move |engine| engine.logout(&token)).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<User>, ApiError> {
    // 有 token 且有效 -> 已认证用户。
    if let Some(token) = bearer_token_header(&headers) {
        if let Ok(user) =
            run_blocking(state.clone(), move |engine| engine.authenticate(&token)).await
        {
            return Ok(Json(user));
        }
    }
    // 无/无效 token：`enabled==false` 全部放行 -> 匿名用户；`enabled==true` -> 401。
    if state.auth.enabled {
        Err(ApiError::unauthorized("missing or invalid bearer token"))
    } else {
        Ok(Json(anonymous_user()))
    }
}

/// 鉴权关闭时返回的占位匿名用户。
fn anonymous_user() -> User {
    User {
        id: String::new(),
        username: String::new(),
        role: shared_types::Role::default(),
        created_at: String::new(),
    }
}

async fn list_users(
    State(state): State<AppState>,
    query: Result<Query<UserParams>, QueryRejection>,
) -> Result<Json<Page<User>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let page = run_blocking(state, move |engine| {
        engine.list_users(params.limit, params.offset)
    })
    .await?;
    Ok(Json(page))
}

async fn create_user(
    State(state): State<AppState>,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let user = run_blocking(state, move |engine| engine.create_user(&request)).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn delete_user(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    run_blocking(state, move |engine| engine.delete_user(&user_id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct UserParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

fn bearer_token_header(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn cors_layer() -> CorsLayer {
    let configured = std::env::var("CORS_ORIGINS").unwrap_or_else(|_| DEFAULT_CORS_ORIGINS.into());
    let origins: Vec<HeaderValue> = configured
        .split(',')
        .filter_map(|origin| origin.trim().parse().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use core_engine::hash_password_with_iterations;
    use serde::de::DeserializeOwned;
    use shared_types::ServiceStatus;
    use tower::ServiceExt;

    fn sample(id: &str) -> ServiceItem {
        ServiceItem {
            id: id.into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        }
    }

    fn test_app() -> Router {
        // 现有服务/工单/资源测试在鉴权关闭下验证语义，独立鉴权测试单独覆盖。
        create_router(AppState::with_auth(
            CoreEngine::new(":memory:").unwrap(),
            AuthConfig { enabled: false },
        ))
    }

    /// 鉴权开启 + 已植入 admin 的 app，返回 (app, engine) 以便取 token。
    /// admin 密码用低迭代哈希直接写库：每个登录请求按编码串迭代数校验（见 core-engine auth 模块）。
    fn auth_app() -> Router {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_test_user(&mut engine, "root", shared_types::Role::Admin);
        create_router(AppState::with_auth(engine, AuthConfig { enabled: true }))
    }

    /// 同 auth_app，额外预植 viewer（vince），省去经 HTTP 建用户的 120k 哈希。
    fn auth_app_with_viewer() -> Router {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        seed_test_user(&mut engine, "root", shared_types::Role::Admin);
        seed_test_user(&mut engine, "vince", shared_types::Role::Viewer);
        create_router(AppState::with_auth(engine, AuthConfig { enabled: true }))
    }

    fn seed_test_user(engine: &mut CoreEngine, username: &str, role: shared_types::Role) {
        let user = User {
            id: uuid::Uuid::new_v4().to_string(),
            username: username.into(),
            role,
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        let password_hash = hash_password_with_iterations("password123", 1_000);
        engine.seed_user_for_test(&user, &password_hash).unwrap();
    }

    async fn send_json(
        app: &Router,
        method: Method,
        uri: &str,
        value: &impl Serialize,
    ) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(serde_json::to_vec(value).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    async fn send(app: &Router, method: Method, uri: &str) -> Response {
        app.clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    async fn decode<T: DeserializeOwned>(response: Response) -> T {
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    async fn assert_error(response: Response, status: StatusCode, code: &str) {
        assert_eq!(response.status(), status);
        let body: serde_json::Value = decode(response).await;
        assert_eq!(body["error"]["code"], code);
        let message = body["error"]["message"].as_str().unwrap_or_default();
        assert!(!message.is_empty(), "error message must not be empty");
    }

    async fn register_sample(app: &Router, item: &ServiceItem) {
        let response = send_json(app, Method::POST, "/api/services", item).await;
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn health_endpoint_responds_ok() {
        let response = send(&test_app(), Method::GET, "/health").await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn register_then_list_services() {
        let app = test_app();
        register_sample(&app, &sample("svc-1")).await;

        let response = send(&app, Method::GET, "/api/services").await;
        assert_eq!(response.status(), StatusCode::OK);

        let page: Page<ServiceItem> = decode(response).await;
        assert_eq!(page.total, 1);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].id, "svc-1");
        assert_eq!(page.limit, shared_types::DEFAULT_PAGE_LIMIT);
    }

    #[tokio::test]
    async fn upserts_services_with_rest_semantics() {
        let app = test_app();
        let item = sample("svc-1");

        let response = send_json(&app, Method::POST, "/api/services", &item).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(
            response
                .headers()
                .get(header::LOCATION)
                .and_then(|value| value.to_str().ok()),
            Some("/api/services/svc-1")
        );

        let response = send(&app, Method::GET, "/api/services/svc-1").await;
        assert_eq!(response.status(), StatusCode::OK);
        let fetched: ServiceItem = decode(response).await;
        assert_eq!(fetched, item);

        let mut updated = item.clone();
        updated.name = "Auth v2".into();
        let response = send_json(&app, Method::POST, "/api/services", &updated).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().get(header::LOCATION).is_none());
    }

    #[tokio::test]
    async fn rejects_invalid_service_with_bad_request() {
        let mut item = sample("svc-1");
        item.id.clear();

        let response = send_json(&test_app(), Method::POST, "/api/services", &item).await;
        assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    }

    #[tokio::test]
    async fn filters_services_by_category() {
        let app = test_app();
        for (id, category) in [("svc-1", "Security"), ("svc-2", "Finance")] {
            let mut item = sample(id);
            item.category = category.into();
            register_sample(&app, &item).await;
        }

        let response = send(&app, Method::GET, "/api/services?category=Finance").await;
        let page: Page<ServiceItem> = decode(response).await;
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].id, "svc-2");
    }

    #[tokio::test]
    async fn paginates_services() {
        let app = test_app();
        for index in 0..3 {
            register_sample(&app, &sample(&format!("svc-{index}"))).await;
        }

        let response = send(&app, Method::GET, "/api/services?limit=2&offset=2").await;
        let page: Page<ServiceItem> = decode(response).await;
        assert_eq!(page.total, 3);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.limit, 2);
        assert_eq!(page.offset, 2);
    }

    #[tokio::test]
    async fn rejects_invalid_pagination() {
        let app = test_app();
        let response = send(&app, Method::GET, "/api/services?limit=0").await;
        assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;

        let response = send(&app, Method::GET, "/api/services?limit=1000").await;
        assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    }

    #[tokio::test]
    async fn malformed_queries_and_bodies_use_the_error_envelope() {
        let app = test_app();

        let response = send(&app, Method::GET, "/api/services?limit=abc").await;
        assert_error(response, StatusCode::BAD_REQUEST, "invalid_query").await;

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/services")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{bad"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_error(response, StatusCode::BAD_REQUEST, "invalid_json").await;

        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/services")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_error(
            response,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
        )
        .await;

        let response = send(&app, Method::GET, "/api/missing").await;
        assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

        let response = send(&app, Method::DELETE, "/api/services").await;
        assert_error(
            response,
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        )
        .await;
    }

    #[tokio::test]
    async fn ticket_lifecycle_through_the_api() {
        let app = test_app();
        register_sample(&app, &sample("svc-1")).await;

        let request = CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "please investigate".into(),
        };
        let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let ticket: ServiceTicket = decode(response).await;
        assert_eq!(ticket.status, TicketStatus::Open);
        assert!(!ticket.ticket_id.is_empty());

        let response = send(
            &app,
            Method::GET,
            &format!("/api/tickets/{}", ticket.ticket_id),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let fetched: ServiceTicket = decode(response).await;
        assert_eq!(fetched, ticket);

        let response = send_json(
            &app,
            Method::PATCH,
            &format!("/api/tickets/{}", ticket.ticket_id),
            &UpdateTicketStatusRequest {
                status: TicketStatus::InProgress,
            },
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let updated: ServiceTicket = decode(response).await;
        assert_eq!(updated.status, TicketStatus::InProgress);

        let response = send(
            &app,
            Method::GET,
            "/api/tickets?service_id=svc-1&status=in_progress",
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let page: Page<ServiceTicket> = decode(response).await;
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].ticket_id, ticket.ticket_id);

        let response = send(&app, Method::GET, "/api/tickets?service_id=svc-2").await;
        let page: Page<ServiceTicket> = decode(response).await;
        assert_eq!(page.total, 0);
    }

    #[tokio::test]
    async fn ticket_errors_map_to_http_statuses() {
        let app = test_app();

        let request = CreateTicketRequest {
            service_id: "missing".into(),
            payload: "hello".into(),
        };
        let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
        assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

        register_sample(&app, &sample("svc-1")).await;
        let request = CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "hello".into(),
        };
        let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
        let ticket: ServiceTicket = decode(response).await;

        let response = send_json(
            &app,
            Method::PATCH,
            &format!("/api/tickets/{}", ticket.ticket_id),
            &UpdateTicketStatusRequest {
                status: TicketStatus::Resolved,
            },
        )
        .await;
        assert_error(response, StatusCode::CONFLICT, "conflict").await;

        let response = send(&app, Method::GET, "/api/tickets/missing").await;
        assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

        let response = send(&app, Method::GET, "/api/tickets?status=bogus").await;
        assert_error(response, StatusCode::BAD_REQUEST, "invalid_ticket_status").await;
    }

    #[tokio::test]
    async fn rejects_invalid_ticket_payload() {
        let app = test_app();
        register_sample(&app, &sample("svc-1")).await;

        let request = CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: String::new(),
        };
        let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
        assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
    }

    // ---- 鉴权测试（契约第 4 条）----

    async fn login_token(app: &Router, username: &str, password: &str) -> String {
        let response = send_json(
            app,
            Method::POST,
            "/api/auth/login",
            &serde_json::json!({ "username": username, "password": password }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = decode(response).await;
        body["token"].as_str().unwrap().to_string()
    }

    async fn send_auth(
        app: &Router,
        method: Method,
        uri: &str,
        token: Option<&str>,
        value: &impl Serialize,
    ) -> Response {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        app.clone()
            .oneshot(
                builder
                    .body(Body::from(serde_json::to_vec(value).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn protected_route_without_token_is_401() {
        let app = auth_app();
        let response = send(&app, Method::GET, "/api/services").await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }

    #[tokio::test]
    async fn invalid_token_is_401() {
        let app = auth_app();
        let response = send_auth(
            &app,
            Method::GET,
            "/api/services",
            Some("bogus-token"),
            &serde_json::json!({}),
        )
        .await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }

    #[tokio::test]
    async fn health_and_login_are_exempt() {
        let app = auth_app();
        let response = send(&app, Method::GET, "/health").await;
        assert_eq!(response.status(), StatusCode::OK);

        let response = send_json(
            &app,
            Method::POST,
            "/api/auth/login",
            &serde_json::json!({ "username": "root", "password": "password123" }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn login_me_logout_flow() {
        let app = auth_app();
        let token = login_token(&app, "root", "password123").await;

        // me
        let response = send_auth(
            &app,
            Method::GET,
            "/api/auth/me",
            Some(&token),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = decode(response).await;
        assert_eq!(body["username"], "root");
        assert_eq!(body["role"], "admin");

        // logout -> 204
        let response = send_auth(
            &app,
            Method::POST,
            "/api/auth/logout",
            Some(&token),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // logout 后 token 失效
        let response = send_auth(
            &app,
            Method::GET,
            "/api/auth/me",
            Some(&token),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn bad_login_is_401() {
        let app = auth_app();
        let response = send_json(
            &app,
            Method::POST,
            "/api/auth/login",
            &serde_json::json!({ "username": "root", "password": "wrong-password" }),
        )
        .await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }

    #[tokio::test]
    async fn viewer_write_is_forbidden() {
        let app = auth_app_with_viewer();
        // 预植 viewer（auth_app_with_viewer）；经 HTTP 建用户路径由 user_management_requires_admin 覆盖
        let viewer = login_token(&app, "vince", "password123").await;

        // viewer 读 OK
        let response = send_auth(
            &app,
            Method::GET,
            "/api/services",
            Some(&viewer),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // viewer 写 -> 403
        let response = send_auth(
            &app,
            Method::POST,
            "/api/services",
            Some(&viewer),
            &sample("svc-1"),
        )
        .await;
        assert_error(response, StatusCode::FORBIDDEN, "forbidden").await;
    }

    #[tokio::test]
    async fn user_management_requires_admin() {
        let app = auth_app();
        let admin = login_token(&app, "root", "password123").await;

        // admin 建 viewer
        let response = send_auth(
            &app,
            Method::POST,
            "/api/users",
            Some(&admin),
            &serde_json::json!({ "username": "vince", "password": "password123", "role": "viewer" }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);

        let viewer = login_token(&app, "vince", "password123").await;

        // viewer GET /api/users -> 403
        let response = send_auth(
            &app,
            Method::GET,
            "/api/users",
            Some(&viewer),
            &serde_json::json!({}),
        )
        .await;
        assert_error(response, StatusCode::FORBIDDEN, "forbidden").await;

        // admin GET /api/users -> 200 Page<User>
        let response = send_auth(
            &app,
            Method::GET,
            "/api/users",
            Some(&admin),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let page: Page<shared_types::User> = decode(response).await;
        assert_eq!(page.total, 2);
    }

    #[tokio::test]
    async fn disabled_auth_allows_everything() {
        let app = test_app(); // enabled = false
                              // 无 token 也可写
        register_sample(&app, &sample("svc-1")).await;
        let response = send(&app, Method::GET, "/api/services").await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}
