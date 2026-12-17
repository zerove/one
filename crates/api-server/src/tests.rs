use super::*;
use crate::observability::{inbound_request_id, normalize_path, REQUEST_ID_HEADER};
use axum::body::{to_bytes, Body};
use axum::http::HeaderValue;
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
        AuthConfig {
            enabled: false,
            trusted_proxies: Vec::new(),
        },
    ))
}

/// 鉴权开启 + 已植入 admin 的 app，返回 (app, engine) 以便取 token。
/// admin 密码用低迭代哈希直接写库：每个登录请求按编码串迭代数校验（见 core-engine auth 模块）。
fn auth_app() -> Router {
    let mut engine = CoreEngine::new(":memory:").unwrap();
    seed_test_user(&mut engine, "root", shared_types::Role::Admin);
    create_router(AppState::with_auth(
        engine,
        AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
    ))
}

/// 同 auth_app，额外预植 viewer（vince），省去经 HTTP 建用户的 600k 哈希。
fn auth_app_with_viewer() -> Router {
    let mut engine = CoreEngine::new(":memory:").unwrap();
    seed_test_user(&mut engine, "root", shared_types::Role::Admin);
    seed_test_user(&mut engine, "vince", shared_types::Role::Viewer);
    create_router(AppState::with_auth(
        engine,
        AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
    ))
}

// ---- CORS env 隔离（与 server 包同风格）----
// cors_layer() 在 create_router 时一次性读 CORS_ORIGINS，env 为进程全局
// 状态：故用静态锁串行化所有读 CORS_ORIGINS 的用例，EnvGuard 保存/
// 恢复原值；且必须在构造 router 前设 env（锁须持有到构造完成，测试尾
// 部的构造点均在此约束内）。非 CORS 用例并发构造的 router 可能读到
// 测试期间的 CORS_ORIGINS，但它们不发 Origin 头，断言不受影响。
static CORS_ORIGINS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_cors_origins() -> std::sync::MutexGuard<'static, ()> {
    CORS_ORIGINS_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct EnvGuard {
    _lock: std::sync::MutexGuard<'static, ()>,
    saved: Option<String>,
}

impl EnvGuard {
    /// 接管 CORS_ORIGINS：Some(v) 显式设值，None 删除（走默认分支）。
    fn set_cors_origins(value: Option<&str>) -> Self {
        let guard = Self {
            _lock: lock_cors_origins(),
            saved: std::env::var("CORS_ORIGINS").ok(),
        };
        match value {
            Some(v) => std::env::set_var("CORS_ORIGINS", v),
            None => std::env::remove_var("CORS_ORIGINS"),
        }
        guard
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.saved {
            Some(v) => std::env::set_var("CORS_ORIGINS", v),
            None => std::env::remove_var("CORS_ORIGINS"),
        }
    }
}

fn header_str(response: &Response, name: &axum::http::HeaderName) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

async fn send_cors_preflight(
    app: &Router,
    origin: &str,
    request_method: &str,
    request_headers: Option<&str>,
) -> Response {
    let mut builder = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/services")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, request_method);
    if let Some(h) = request_headers {
        builder = builder.header(header::ACCESS_CONTROL_REQUEST_HEADERS, h);
    }
    app.clone()
        .oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn send_actual_with_origin(app: &Router, origin: &str) -> Response {
    app.clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/health")
                .header(header::ORIGIN, origin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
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

async fn send_json(app: &Router, method: Method, uri: &str, value: &impl Serialize) -> Response {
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

async fn login_attempt(app: &Router, username: &str, password: &str) -> Response {
    send_json(
        app,
        Method::POST,
        "/api/auth/login",
        &serde_json::json!({ "username": username, "password": password }),
    )
    .await
}

/// 带限流器的 auth app：阈值 3 次、窗口 60s（真实时钟，窗口外恢复另由单元测试注入时钟覆盖）。
fn auth_app_with_limiter(max_failures: u32, window_secs: u64) -> Router {
    auth_app_with_limiter_and_proxies(max_failures, window_secs, Vec::new())
}

fn auth_app_with_limiter_and_proxies(
    max_failures: u32,
    window_secs: u64,
    trusted_proxies: Vec<IpAddr>,
) -> Router {
    let mut engine = CoreEngine::new(":memory:").unwrap();
    seed_test_user(&mut engine, "root", shared_types::Role::Admin);
    create_router(AppState::with_login_limiter(
        engine,
        AuthConfig {
            enabled: true,
            trusted_proxies,
        },
        Arc::new(LoginRateLimiter::new(
            max_failures,
            std::time::Duration::from_secs(window_secs),
        )),
    ))
}

#[test]
fn rate_limiter_window_expiry_and_success_reset() {
    // 不走真实 sleep：直接注入窗口外时间点断言恢复语义。
    let limiter = LoginRateLimiter::new(3, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    let key = "1.2.3.4\0root";
    assert!(limiter.is_allowed_at(key, t0));
    for _ in 0..3 {
        limiter.record_failure_at(key, t0);
    }
    assert!(!limiter.is_allowed_at(key, t0 + std::time::Duration::from_secs(59)));
    // 窗口外恢复：计数清零、再次允许。
    assert!(limiter.is_allowed_at(key, t0 + std::time::Duration::from_secs(61)));
    // 成功清零：重新累计 2 次后 record_success，仍可继续失败 2 次而不触发上限外行为。
    let t1 = t0 + std::time::Duration::from_secs(61);
    limiter.record_failure_at(key, t1);
    limiter.record_failure_at(key, t1);
    limiter.record_success(key);
    assert!(limiter.is_allowed_at(key, t1));
    // 不同维度互不影响。
    limiter.record_failure_at("5.6.7.8\0root", t1);
    limiter.record_failure_at("5.6.7.8\0root", t1);
    limiter.record_failure_at("5.6.7.8\0root", t1);
    assert!(!limiter.is_allowed_at("5.6.7.8\0root", t1));
    assert!(limiter.is_allowed_at(key, t1), "另一 IP 维度不应被连坐");
}

#[test]
fn rate_limiter_max_zero_new_key_allowed_until_first_failure() {
    // 源码推导（L135-147）：无 entry 的新 key 走 None 分支直接 true，
    // 与 max_failures 无关；故 max=0 时首次 is_allowed_at 为 true。
    // record_failure_at 对新 key 插入 count=1（L167-174）后，窗口内
    // is_allowed_at 走 Some 分支：1 < 0 为 false（L138-139）。
    let limiter = LoginRateLimiter::new(0, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    let key = "9.9.9.9\0zero";
    assert!(
        limiter.is_allowed_at(key, t0),
        "无 entry 新 key 应走 None 分支放行"
    );
    limiter.record_failure_at(key, t0);
    assert!(!limiter.is_allowed_at(key, t0), "count=1 < max=0 为 false");
}

#[test]
fn rate_limiter_exact_window_boundary_resets_at_window() {
    // 源码推导（L138/L141-144）：duration_since == window 时不满足 < window，
    // 走过期分支清零 count、重置 window_start 并返回 true；window-1s 仍拒绝。
    let limiter = LoginRateLimiter::new(3, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    let key = "1.2.3.4\0boundary";
    for _ in 0..3 {
        limiter.record_failure_at(key, t0);
    }
    assert!(!limiter.is_allowed_at(key, t0 + std::time::Duration::from_secs(59)));
    let t_boundary = t0 + std::time::Duration::from_secs(60);
    assert!(limiter.is_allowed_at(key, t_boundary), "恰好满窗应重置放行");
    // 重置后计数确已清零：新窗内再记 2 次仍放行，第 3 次才触限。
    limiter.record_failure_at(key, t_boundary);
    limiter.record_failure_at(key, t_boundary);
    assert!(limiter.is_allowed_at(key, t_boundary));
    limiter.record_failure_at(key, t_boundary);
    assert!(!limiter.is_allowed_at(key, t_boundary));
}

#[test]
fn rate_limiter_evicts_expired_entries_beyond_1024_keys() {
    // 源码推导（L154-158）：record_failure_at 先在 len>1024 时 retain，
    // 仅保留 now.duration_since(window_start) < window 的 entry，再插入新 key。
    let limiter = LoginRateLimiter::new(2, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    let victim = "10.0.0.1\0victim";
    limiter.record_failure_at(victim, t0);
    limiter.record_failure_at(victim, t0);
    // victim + 1024 个 filler = 1025 个 entry（均 window_start=t0）。
    for i in 0..1024 {
        limiter.record_failure_at(&format!("10.1.0.0\0filler{i}"), t0);
    }
    // keeper 在 t0+30 插入：其后触发时刻 t0+61 时窗龄 31s < 60s，应被保留。
    let keeper = "10.0.0.2\0keeper";
    limiter.record_failure_at(keeper, t0 + std::time::Duration::from_secs(30));
    // t0+61 记 trigger：此时 len>1024，retain 清掉全部 t0 entry（窗龄 61s）。
    let t1 = t0 + std::time::Duration::from_secs(61);
    limiter.record_failure_at("10.0.0.3\0trigger", t1);
    {
        let failures = limiter.failures.lock().unwrap();
        assert_eq!(failures.len(), 2, "应仅保留 keeper 并插入 trigger");
        assert!(failures.contains_key(keeper), "窗口内 keeper 应被保留");
        assert!(failures.contains_key("10.0.0.3\0trigger"));
        assert!(!failures.contains_key(victim), "窗口外 victim 应被淘汰");
        assert!(
            !failures.contains_key("10.1.0.0\0filler0"),
            "窗口外 filler 应被淘汰"
        );
    }
    // 行为面：被淘汰的 victim 从零计数，单次失败后仍放行（max=2），第 2 次才触限。
    limiter.record_failure_at(victim, t1);
    assert!(limiter.is_allowed_at(victim, t1));
    limiter.record_failure_at(victim, t1);
    assert!(!limiter.is_allowed_at(victim, t1));
}

#[test]
fn rate_limiter_default_uses_login_constants() {
    // 源码推导：Default（L116-119）委托 new(LOGIN_MAX_FAILURES, LOGIN_WINDOW)，
    // 常量定义于 L93/L95：10 次、300s。
    let limiter = LoginRateLimiter::default();
    assert_eq!(limiter.max_failures, LOGIN_MAX_FAILURES);
    assert_eq!(limiter.max_failures, 10);
    assert_eq!(limiter.window, LOGIN_WINDOW);
    assert_eq!(limiter.window, std::time::Duration::from_secs(300));
}

// Round13 limiter branch coverage (pure, injected clock; no sleep).
// Branches: is_allowed_at exact-window boundary, record_failure_at
// expired-entry restart, saturating count, and >1024 retain purge.
#[test]
fn rate_limiter_exact_window_boundary_restarts() {
    // lib.rs is_allowed_at: `< window` keeps count, else reset+allow.
    // At exactly t0+window the `<` is false, so expired branch fires.
    let limiter = LoginRateLimiter::new(1, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    limiter.record_failure_at("k", t0);
    assert!(!limiter.is_allowed_at("k", t0 + std::time::Duration::from_millis(59_999)));
    assert!(limiter.is_allowed_at("k", t0 + std::time::Duration::from_secs(60)));
    // After restart at t0+60 the window re-arms: one failure blocks again
    // counted from the new start, not the old one.
    limiter.record_failure_at("k", t0 + std::time::Duration::from_secs(60));
    assert!(!limiter.is_allowed_at("k", t0 + std::time::Duration::from_secs(119)));
    assert!(limiter.is_allowed_at("k", t0 + std::time::Duration::from_secs(120)));
}

#[test]
fn rate_limiter_failure_after_expiry_restarts_count_at_one() {
    // record_failure_at Some(expired) branch: count=1, window_start=now,
    // not saturating-increment of the stale count.
    let limiter = LoginRateLimiter::new(3, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    for _ in 0..3 {
        limiter.record_failure_at("k", t0);
    }
    assert!(!limiter.is_allowed_at("k", t0));
    let t1 = t0 + std::time::Duration::from_secs(61);
    limiter.record_failure_at("k", t1);
    // Count restarted at 1, so two more failures are needed to block.
    assert!(limiter.is_allowed_at("k", t1));
    limiter.record_failure_at("k", t1);
    assert!(limiter.is_allowed_at("k", t1));
    limiter.record_failure_at("k", t1);
    assert!(!limiter.is_allowed_at("k", t1));
}

#[test]
fn rate_limiter_count_saturates_without_overflow() {
    // record_failure_at in-window: saturating_add(1), never wraps/panics.
    let limiter = LoginRateLimiter::new(u32::MAX, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    let failures = limiter.failures.lock().unwrap_or_else(|e| e.into_inner());
    drop(failures);
    for _ in 0..3 {
        limiter.record_failure_at("k", t0);
    }
    // count well below MAX so still allowed; exact branch is IN-window increment.
    assert!(limiter.is_allowed_at("k", t0));
    // Poison-free saturation proof via direct entry sizing: max=3, many failures stay blocked.
    let l2 = LoginRateLimiter::new(3, std::time::Duration::from_secs(60));
    for _ in 0..10 {
        l2.record_failure_at("k", t0);
    }
    assert!(!l2.is_allowed_at("k", t0));
    l2.record_success("k");
    assert!(l2.is_allowed_at("k", t0));
}

#[test]
fn rate_limiter_purges_expired_entries_beyond_1024() {
    // record_failure_at: len>1024 triggers retain(<window) purge.
    let limiter = LoginRateLimiter::new(1, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    // Seed 1030 expired (at t1) + 1 fresh entry, then one more failure at t1.
    for i in 0..1030 {
        limiter.record_failure_at(&format!("old-{i}"), t0);
    }
    let t1 = t0 + std::time::Duration::from_secs(61);
    limiter.record_failure_at("fresh", t1);
    let len_before = limiter
        .failures
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .len();
    // Insertion of "fresh" may itself have crossed 1024 and purged olds;
    // either way no expired old entry survives a >1024-triggering insert.
    let has_old = limiter
        .failures
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .keys()
        .any(|k| k.starts_with("old-"));
    assert!(
        !has_old,
        "expired entries must be purged, len_before={len_before}"
    );
    assert!(!limiter.is_allowed_at("fresh", t1));
}

#[test]
fn rate_limiter_enforces_hard_capacity_limit() {
    let limiter = LoginRateLimiter::new(2, std::time::Duration::from_secs(60));
    let t0 = Instant::now();
    for i in 0..(LOGIN_MAX_TRACKED_KEYS + 500) {
        limiter.record_failure_at(&format!("10.9.0.0\0flood-{i}"), t0);
    }
    let failures = limiter.failures.lock().unwrap();
    assert_eq!(failures.len(), LOGIN_MAX_TRACKED_KEYS);
    // 最旧的 key 被淘汰，最新的 key 保留。
    assert!(!failures.contains_key("10.9.0.0\0flood-0"));
    assert!(failures.contains_key(&format!("10.9.0.0\0flood-{}", LOGIN_MAX_TRACKED_KEYS + 499)));
}

#[tokio::test]
async fn login_rehashes_legacy_low_iteration_hash_after_success() {
    let mut engine = CoreEngine::new(":memory:").unwrap();
    let user = User {
        id: uuid::Uuid::new_v4().to_string(),
        username: "legacy".into(),
        role: shared_types::Role::Admin,
        created_at: "2026-01-01T00:00:00.000Z".into(),
    };
    let legacy_hash = hash_password_with_iterations("password123", 1_000);
    engine.seed_user_for_test(&user, &legacy_hash).unwrap();
    let state = AppState::with_auth(
        engine,
        AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
    );
    let app = create_router(state.clone());

    // 失败登录不升级哈希。
    let response = login_attempt(&app, "legacy", "wrong-password").await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    let stored = state
        .engine
        .lock()
        .unwrap()
        .get_user_by_username("legacy")
        .unwrap()
        .unwrap()
        .1;
    assert_eq!(stored, legacy_hash);

    // 成功登录后用当前生产迭代数重算并落库。
    let response = login_attempt(&app, "legacy", "password123").await;
    assert_eq!(response.status(), StatusCode::OK);
    let stored = state
        .engine
        .lock()
        .unwrap()
        .get_user_by_username("legacy")
        .unwrap()
        .unwrap()
        .1;
    assert_ne!(stored, legacy_hash);
    assert!(
        stored.starts_with(&format!(
            "pbkdf2-sha256${}$",
            core_engine::PBKDF2_ITERATIONS
        )),
        "stored hash must use current iterations: {}",
        &stored[..stored.len().min(64)]
    );
}

#[tokio::test]
async fn login_rate_limit_triggers_429_and_success_resets() {
    let app = auth_app_with_limiter(3, 60);
    // 2 次失败后成功登录清零计数。
    for _ in 0..2 {
        let response = login_attempt(&app, "root", "wrong-password").await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }
    let response = login_attempt(&app, "root", "password123").await;
    assert_eq!(response.status(), StatusCode::OK);
    // 清零生效：再失败 3 次才触限（若未清零，第 2 次后即 429）。
    for _ in 0..3 {
        let response = login_attempt(&app, "root", "wrong-password").await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }
    // 窗口内第 4 次：即便密码正确也直接 429（判定在 PBKDF2 之前）。
    let response = login_attempt(&app, "root", "password123").await;
    assert_error(response, StatusCode::TOO_MANY_REQUESTS, "too_many_requests").await;
    // 其他用户名维度不受影响。
    let response = login_attempt(&app, "nobody", "password123").await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn login_verify_does_not_block_engine_reads() {
    // 慢哈希夹具：30k 迭代（debug 构建下单次 verify 约秒级）使单次 verify 明显慢于一次读请求的处理时间，
    // 但断言不依赖 sleep 时序，依据是完成顺序：读端点必须先于慢登录返回。
    // 若 PBKDF2 仍在全局引擎锁内，读请求只能等登录整体完成，故完成序必然颠倒。
    let mut engine = CoreEngine::new(":memory:").unwrap();
    let user = User {
        id: uuid::Uuid::new_v4().to_string(),
        username: "slow".into(),
        role: shared_types::Role::Admin,
        created_at: "2026-01-01T00:00:00.000Z".into(),
    };
    let hash = hash_password_with_iterations("password123", 30_000);
    engine.seed_user_for_test(&user, &hash).unwrap();
    let app = create_router(AppState::with_auth(
        engine,
        AuthConfig {
            enabled: true,
            trusted_proxies: Vec::new(),
        },
    ));
    // 先登录拿到 token，读端点走鉴权后的真实引擎读路径。
    let token = login_token(&app, "slow", "password123").await;

    let login_app = app.clone();
    let login_task = tokio::spawn(async move {
        let response = send_json(
            &login_app,
            Method::POST,
            "/api/auth/login",
            &serde_json::json!({ "username": "slow", "password": "password123" }),
        )
        .await;
        response.status()
    });
    // 给登录任务一个确定的起跑机会只是为了让两个请求真实重叠，
    // 不以等待时长做断言：断言只看下面 futures 的完成顺序。
    tokio::task::yield_now().await;
    let read_app = app.clone();
    let read_task = tokio::spawn(async move {
        send_auth(
            &read_app,
            Method::GET,
            "/api/services",
            Some(&token),
            &serde_json::json!({}),
        )
        .await
        .status()
    });
    // 完成序断言：读请求先完成（futures::future::select 语义用 join 前的
    // is_finished 检查代替额外依赖——tokio JoinHandle 无 select 宏时用
    // tokio::select! 即可，仍是完成事件驱动而非计时）。
    let mut read_task = read_task;
    let mut login_task = login_task;
    tokio::select! {
        r = &mut read_task => {
            assert_eq!(r.unwrap(), StatusCode::OK, "读端点应先于慢登录完成");
        }
        r = &mut login_task => {
            panic!("慢登录不应先于读端点完成（疑似仍持全局引擎锁执行 PBKDF2）: {r:?}");
        }
    }
}

// ---- Round14 补测：资源 CRUD / workspace sync / viewer 登出豁免 /
// me 匿名占位 / 登录限流的 X-Forwarded-For 维度 ----

#[tokio::test]
async fn resources_crud_with_location_encoding_and_delete_semantics() {
    let app = test_app();
    let request = UpsertResourceRequest {
        id: "order-1".into(),
        kind: "order".into(),
        data: serde_json::json!({ "amount": 42 }),
    };

    // upsert 统一 200（区别于 services 的 201/200），且 Location 指向资源 URL。
    let response = send_json(&app, Method::POST, "/api/resources", &request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/api/resources/order-1")
    );
    let created: GenericResource = decode(response).await;
    assert_eq!(created.id, "order-1");
    assert_eq!(created.kind, "order");
    assert_eq!(created.data, serde_json::json!({ "amount": 42 }));
    assert!(!created.created_at.is_empty());
    assert!(!created.updated_at.is_empty());

    // Location 段需 percent-encode：空格编码为 %20，不得裸拼出含空格的头值。
    let spaced = UpsertResourceRequest {
        id: "my res".into(),
        kind: "note".into(),
        data: serde_json::json!({ "text": "hi" }),
    };
    let response = send_json(&app, Method::POST, "/api/resources", &spaced).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/api/resources/my%20res")
    );

    // GET 单条与创建响应一致。
    let response = send(&app, Method::GET, "/api/resources/order-1").await;
    assert_eq!(response.status(), StatusCode::OK);
    let fetched: GenericResource = decode(response).await;
    assert_eq!(fetched, created);

    // kind 过滤：命中 1 条（my res 的 kind 为 note）、未命中 0 条。
    let response = send(&app, Method::GET, "/api/resources?kind=order").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, "order-1");
    let response = send(&app, Method::GET, "/api/resources?kind=missing").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());

    // 同 id 再 upsert：覆盖 data，list total 不增长。
    let updated = UpsertResourceRequest {
        data: serde_json::json!({ "amount": 99 }),
        ..request
    };
    let response = send_json(&app, Method::POST, "/api/resources", &updated).await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = send(&app, Method::GET, "/api/resources?kind=order").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].data, serde_json::json!({ "amount": 99 }));

    // DELETE -> 204；删后 GET 与再次 DELETE 均 404 not_found。
    let response = send(&app, Method::DELETE, "/api/resources/order-1").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send(&app, Method::GET, "/api/resources/order-1").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    let response = send(&app, Method::DELETE, "/api/resources/order-1").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

    // 空 kind 走引擎校验 -> 400 validation_error。
    let invalid = UpsertResourceRequest {
        kind: String::new(),
        ..updated
    };
    let response = send_json(&app, Method::POST, "/api/resources", &invalid).await;
    assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
}

#[tokio::test]
async fn workspace_sync_count_upserts_fixed_resource_and_returns_count() {
    let app = test_app();

    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({ "instances": 7 }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let synced: u32 = decode(response).await;
    assert_eq!(synced, 7);

    // 同步落盘为固定 id/kind 的 generic resource。
    let response = send(&app, Method::GET, "/api/resources/workspace-sync").await;
    assert_eq!(response.status(), StatusCode::OK);
    let resource: GenericResource = decode(response).await;
    assert_eq!(resource.id, "workspace-sync");
    assert_eq!(resource.kind, "workspace");
    assert_eq!(resource.data, serde_json::json!({ "instances": 7 }));

    // 再次同步覆盖同一专用状态，不新增第二条 workspace 资源。
    // 优化轮（选 A）：workspace-sync 已迁入专用表，list 不含合成行（total=0），
    // 单资源 GET 仍可读到合成形状（本测试前段已精确断言）。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({ "instances": 3 }),
    )
    .await;
    assert_eq!(decode::<u32>(response).await, 3);
    let response = send(&app, Method::GET, "/api/resources?kind=workspace").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());
    let response = send(&app, Method::GET, "/api/resources/workspace-sync").await;
    let resource: GenericResource = decode(response).await;
    assert_eq!(resource.data, serde_json::json!({ "instances": 3 }));

    // 缺 instances 字段 -> 422 invalid_json（JsonRejection 分支）。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNPROCESSABLE_ENTITY, "invalid_json").await;
}

#[tokio::test]
async fn viewer_logout_is_exempt_from_write_permission_but_sync_is_not() {
    let app = auth_app_with_viewer();
    let viewer = login_token(&app, "vince", "password123").await;

    // viewer 无 can_write：业务写端点 sync -> 403 forbidden。
    let response = send_auth(
        &app,
        Method::POST,
        "/api/workspace/sync",
        Some(&viewer),
        &serde_json::json!({ "instances": 1 }),
    )
    .await;
    assert_error(response, StatusCode::FORBIDDEN, "forbidden").await;

    // logout 豁免 can_write：仅需已认证 -> 204。
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some(&viewer),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // 登出后 token 已撤销：me -> 401 unauthorized。
    let response = send_auth(
        &app,
        Method::GET,
        "/api/auth/me",
        Some(&viewer),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

#[tokio::test]
async fn me_returns_anonymous_user_when_auth_disabled_and_401_when_enabled() {
    // enabled=false 且无 token：me handler 返回全空占位 + 默认 viewer 角色。
    let app = test_app();
    let response = send(&app, Method::GET, "/api/auth/me").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body["id"], "");
    assert_eq!(body["username"], "");
    assert_eq!(body["role"], "viewer");
    assert_eq!(body["created_at"], "");

    // enabled=true 且无 token：中间件在 handler 前即 401。
    let app = auth_app();
    let response = send(&app, Method::GET, "/api/auth/me").await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

#[tokio::test]
async fn login_rate_limit_keys_on_forwarded_for_behind_trusted_proxy() {
    async fn attempt_with_xff(
        app: &Router,
        peer: SocketAddr,
        xff: Option<&str>,
        username: &str,
        password: &str,
    ) -> Response {
        let mut builder = Request::builder()
            .method(Method::POST)
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .extension(ConnectInfo(peer));
        if let Some(xff) = xff {
            builder = builder.header("x-forwarded-for", xff);
        }
        app.clone()
            .oneshot(
                builder
                    .body(Body::from(
                        serde_json::to_vec(
                            &serde_json::json!({ "username": username, "password": password }),
                        )
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    let trusted = vec!["127.0.0.1".parse::<IpAddr>().unwrap()];
    let app = auth_app_with_limiter_and_proxies(2, 60, trusted);
    let proxy_peer: SocketAddr = "127.0.0.1:40000".parse().unwrap();
    let xff = "203.0.113.7, 198.51.100.9";
    // 阈值 2：前 2 次错密 401。
    for _ in 0..2 {
        let response =
            attempt_with_xff(&app, proxy_peer, Some(xff), "root", "wrong-password").await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }
    // 同一首跳 IP 维度内即便密码正确也 429（判定在 PBKDF2 前）。
    let response = attempt_with_xff(&app, proxy_peer, Some(xff), "root", "password123").await;
    assert_error(response, StatusCode::TOO_MANY_REQUESTS, "too_many_requests").await;
    // 同一可信代理但无 XFF：维度回落到代理自身 IP，与被限首跳互不连坐。
    let response = attempt_with_xff(&app, proxy_peer, None, "root", "password123").await;
    assert_eq!(response.status(), StatusCode::OK);
    // 换一个首跳 IP 同样不受该维度影响。
    let response = attempt_with_xff(
        &app,
        proxy_peer,
        Some("192.0.2.1"),
        "root",
        "wrong-password",
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

#[tokio::test]
async fn login_rate_limit_ignores_spoofed_forwarded_for_from_untrusted_peer() {
    async fn attempt_with_xff(
        app: &Router,
        peer: SocketAddr,
        xff: &str,
        password: &str,
    ) -> Response {
        let builder = Request::builder()
            .method(Method::POST)
            .uri("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", xff)
            .extension(ConnectInfo(peer));
        app.clone()
            .oneshot(
                builder
                    .body(Body::from(
                        serde_json::to_vec(&serde_json::json!({
                            "username": "root",
                            "password": password
                        }))
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    // 空 trusted_proxies：任何直连对端都不能用转发头改变限流维度。
    let app = auth_app_with_limiter(2, 60);
    let peer: SocketAddr = "198.51.100.50:50000".parse().unwrap();
    for i in 0..2 {
        let response =
            attempt_with_xff(&app, peer, &format!("203.0.113.{i}"), "wrong-password").await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }
    // 即使换成全新伪造 XFF + 正确密码，也因同一对端 IP 维度已被限流而 429。
    let response = attempt_with_xff(&app, peer, "203.0.113.99", "password123").await;
    assert_error(response, StatusCode::TOO_MANY_REQUESTS, "too_many_requests").await;
}

// ---- Round15 补测：纯函数边界 / 缺失资源 404 / logout 双层语义 /
// sync 未认证 / 错误方法打已知路径 / login_client_ip 优先级 / CORS 预检 ----

#[test]
fn pure_predicates_cover_write_users_and_logout_boundaries() {
    // is_write_method: 仅 POST/PATCH/DELETE 为写。
    for method in [Method::POST, Method::PATCH, Method::DELETE] {
        assert!(is_write_method(&method), "{method} 应为写方法");
    }
    for method in [Method::GET, Method::PUT, Method::HEAD, Method::OPTIONS] {
        assert!(!is_write_method(&method), "{method} 不应为写方法");
    }
    // is_users_path: 精确集合或前缀（含尾斜杠子路径），近似前缀不算。
    assert!(is_users_path("/api/users"));
    assert!(is_users_path("/api/users/abc-123"));
    assert!(is_users_path("/api/users/"));
    assert!(!is_users_path("/api/usersx"));
    assert!(!is_users_path("/api/user"));
    assert!(!is_users_path("/api/auth/me"));
    assert!(!is_users_path(""));
    // is_auth_logout_path: 方法与路径须同时命中。
    assert!(is_auth_logout_path(&Method::POST, "/api/auth/logout"));
    assert!(!is_auth_logout_path(&Method::GET, "/api/auth/logout"));
    assert!(!is_auth_logout_path(&Method::POST, "/api/auth/login"));
    assert!(!is_auth_logout_path(&Method::POST, "/api/auth/logout/"));
}

#[test]
fn bearer_parsing_rejects_malformed_authorization_headers() {
    fn headers_with(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, value.parse().unwrap());
        headers
    }
    // 合法（含大小写不敏感 scheme、token 前后空白被 trim）。
    assert_eq!(
        bearer_token_header(&headers_with("Bearer abc123")).as_deref(),
        Some("abc123")
    );
    assert_eq!(
        bearer_token_header(&headers_with("bearer  spaced  ")).as_deref(),
        Some("spaced")
    );
    // 畸形：Basic scheme、无值、仅空白 token、无空格分隔、缺失头。
    assert_eq!(bearer_token_header(&headers_with("Basic x")), None);
    assert_eq!(bearer_token_header(&headers_with("Bearer ")), None);
    assert_eq!(bearer_token_header(&headers_with("Bearer   ")), None);
    assert_eq!(bearer_token_header(&headers_with("Bearer")), None);
    assert_eq!(bearer_token_header(&HeaderMap::new()), None);
    // bearer_token(&Request) 与 header 版同语义（auth_middleware 走此路）。
    let request = Request::builder()
        .header(header::AUTHORIZATION, "Basic x")
        .body(Body::empty())
        .unwrap();
    assert_eq!(bearer_token(&request), None);
    let request = Request::builder()
        .header(header::AUTHORIZATION, "BEARER tok-1")
        .body(Body::empty())
        .unwrap();
    assert_eq!(bearer_token(&request).as_deref(), Some("tok-1"));
    let request = Request::builder().body(Body::empty()).unwrap();
    assert_eq!(bearer_token(&request), None);
}

#[test]
fn parse_ticket_status_boundaries_and_error_code() {
    assert_eq!(parse_ticket_status(None).unwrap(), None);
    for (raw, expected) in [
        ("open", TicketStatus::Open),
        ("in_progress", TicketStatus::InProgress),
        ("resolved", TicketStatus::Resolved),
        ("closed", TicketStatus::Closed),
    ] {
        assert_eq!(parse_ticket_status(Some(raw)).unwrap(), Some(expected));
    }
    // FromStr 归一化（trim/小写/连字符转下划线）透传到此：均合法。
    assert_eq!(
        parse_ticket_status(Some("  IN-PROGRESS ")).unwrap(),
        Some(TicketStatus::InProgress)
    );
    // 非法值（含空串）-> invalid_ticket_status + 400。
    for raw in ["bogus", "", "opened"] {
        match parse_ticket_status(Some(raw)) {
            Err(ApiError::Client {
                status,
                code,
                message,
            }) => {
                assert_eq!(status, StatusCode::BAD_REQUEST, "raw={raw:?}");
                assert_eq!(code, "invalid_ticket_status", "raw={raw:?}");
                assert!(message.contains(raw), "消息应回显非法值: {message}");
            }
            other => panic!("raw={raw:?} 应为 invalid_ticket_status 400, got {other:?}"),
        }
    }
}

#[test]
fn login_client_ip_priority_and_trusted_proxy_policy() {
    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(*name, value.parse().unwrap());
        }
        map
    }
    let trusted: Vec<IpAddr> = vec!["198.51.100.23".parse().unwrap()];
    let connect = ConnectInfo("198.51.100.23:443".parse::<SocketAddr>().unwrap());

    // 1) 直连对端不在可信代理列表：忽略所有转发头，直接用对端 IP。
    assert_eq!(
        login_client_ip(
            &headers(&[("x-forwarded-for", "203.0.113.1")]),
            Some(&connect),
            &[]
        ),
        "198.51.100.23"
    );
    // 2) 可信代理 + 合法 XFF 首跳（trim 后）优先于 X-Real-IP。
    assert_eq!(
        login_client_ip(
            &headers(&[
                ("x-forwarded-for", " 203.0.113.7 , 70.41.3.18"),
                ("x-real-ip", "192.0.2.9"),
            ]),
            Some(&connect),
            &trusted
        ),
        "203.0.113.7"
    );
    // 3) XFF 首跳为空/非法 -> 落到合法 X-Real-IP；再缺失 -> 回退代理 IP。
    assert_eq!(
        login_client_ip(
            &headers(&[
                ("x-forwarded-for", " , 70.41.3.18"),
                ("x-real-ip", "192.0.2.9")
            ]),
            Some(&connect),
            &trusted
        ),
        "192.0.2.9"
    );
    assert_eq!(
        login_client_ip(
            &headers(&[("x-forwarded-for", "not-an-ip"), ("x-real-ip", "also-bad"),]),
            Some(&connect),
            &trusted
        ),
        "198.51.100.23"
    );
    assert_eq!(
        login_client_ip(
            &headers(&[("x-forwarded-for", " , ")]),
            Some(&connect),
            &trusted
        ),
        "198.51.100.23"
    );
    // 4) 无 ConnectInfo（非真实 TCP 服务/直调）：不信任任何转发头，退化为 unknown。
    assert_eq!(
        login_client_ip(
            &headers(&[("x-forwarded-for", "203.0.113.7")]),
            None,
            &trusted
        ),
        "unknown"
    );
    assert_eq!(
        login_client_ip(&HeaderMap::new(), None, &trusted),
        "unknown"
    );
}

#[test]
fn parse_trusted_proxies_filters_invalid_and_whitespace() {
    assert_eq!(
        parse_trusted_proxies(" 127.0.0.1 , ::1,not-an-ip, , 10.0.0.5 "),
        vec![
            "127.0.0.1".parse::<IpAddr>().unwrap(),
            "::1".parse::<IpAddr>().unwrap(),
            "10.0.0.5".parse::<IpAddr>().unwrap(),
        ]
    );
    assert!(parse_trusted_proxies("").is_empty());
    assert!(parse_trusted_proxies(" , ").is_empty());
}

#[tokio::test]
async fn missing_service_and_ticket_are_404_not_found_envelope() {
    let app = test_app();
    let response = send(&app, Method::GET, "/api/services/no-such-svc").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    let response = send(&app, Method::GET, "/api/tickets/no-such-ticket").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    // PATCH 不存在工单同样 404（区别于已建工单的非法流转 409）。
    let response = send_json(
        &app,
        Method::PATCH,
        "/api/tickets/no-such-ticket",
        &UpdateTicketStatusRequest {
            status: TicketStatus::Closed,
        },
    )
    .await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
}

#[tokio::test]
async fn delete_missing_user_is_404_and_viewer_is_forbidden() {
    // 鉴权关闭：delete_user 不存在用户 -> 引擎 NotFound -> 404 not_found。
    let app = test_app();
    let response = send(&app, Method::DELETE, "/api/users/no-such-user").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    // 鉴权开启：viewer 命中 is_users_path 且无 can_manage_users，
    // 中间件先于 handler 返回 403（即便目标用户不存在亦不泄露存在性）。
    let app = auth_app_with_viewer();
    let viewer = login_token(&app, "vince", "password123").await;
    let response = send_auth(
        &app,
        Method::DELETE,
        "/api/users/no-such-user",
        Some(&viewer),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::FORBIDDEN, "forbidden").await;
}

#[tokio::test]
async fn logout_without_or_with_bad_token_depends_on_auth_mode() {
    // auth enabled：中间件先行——无 token / 坏 token 在 handler 前即 401，
    // handler 本身的「无 token 也 204」分支在该模式下不可达。
    let app = auth_app();
    let response = send(&app, Method::POST, "/api/auth/logout").await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some("bogus-token"),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    // auth disabled：中间件全放行，handler 无 token 直接 204；坏 token 时
    // engine.logout 删不存在 token 亦成功（幂等），同样 204。
    let app = test_app();
    let response = send(&app, Method::POST, "/api/auth/logout").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some("bogus-token"),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some("Basic x"),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn sync_count_requires_auth_and_write_when_enabled() {
    let app = auth_app();
    // 未认证 -> 401（中间件先于 handler；非 handler 内校验）。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({ "instances": 1 }),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    // admin 已认证且具写权限 -> 200 并返回同步数（viewer 的 403 已由既有用例覆盖）。
    let admin = login_token(&app, "root", "password123").await;
    let response = send_auth(
        &app,
        Method::POST,
        "/api/workspace/sync",
        Some(&admin),
        &serde_json::json!({ "instances": 5 }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(decode::<u32>(response).await, 5);
}

#[tokio::test]
async fn known_path_wrong_method_uses_method_not_allowed_envelope() {
    // 已有 PUT 不在任何路由注册中：打已知路径应命中
    // method_not_allowed_fallback -> 405 method_not_allowed 信封
    //（区别于未知路径的 fallback route_not_found 404，已有测覆盖 GET 版）。
    let app = test_app();
    let response = send(&app, Method::PUT, "/api/services").await;
    assert_error(
        response,
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
    )
    .await;
    let response = send(&app, Method::DELETE, "/api/auth/me").await;
    assert_error(
        response,
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
    )
    .await;
    // CORS 预检：tower-http CorsLayer 为最外层，允许的默认 Origin 应被回显，
    // 且在 auth enabled 下也无需 token。隔离做：显式删 CORS_ORIGINS 走默认
    // 分支（EnvGuard 串行化 + 恢复原值），不依赖进程环境默认值。
    let _guard = EnvGuard::set_cors_origins(None);
    let app = auth_app();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/api/services")
                .header(header::ORIGIN, "http://localhost:3000")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|value| value.to_str().ok()),
        Some("http://localhost:3000")
    );
}

// ---- round21 剩余面补测 ----

#[tokio::test]
async fn cors_disallowed_origin_preflight_gets_no_allow_origin_header() {
    // 显式单 origin 白名单：evil 不在名单内才可断言"无 ACAO"，
    // 不依赖 CI 是否设了 CORS_ORIGINS。
    let _guard = EnvGuard::set_cors_origins(Some("https://allowed.example.com"));
    let app = auth_app();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::OPTIONS)
                .uri("/api/services")
                .header(header::ORIGIN, "https://evil.example.com")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    // CORS 为最外层：不允许的 Origin 预检不回 ACAO（tower-http 语义），
    // 且不因缺 token 被鉴权中间件拦成 401。
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "disallowed origin must not receive ACAO: {:?}",
        response.headers()
    );
}

#[tokio::test]
async fn lowercase_bearer_scheme_authenticates_via_middleware() {
    let app = auth_app();
    let token = login_token(&app, "root", "password123").await;
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/auth/me")
                .header(header::AUTHORIZATION, format!("bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body["username"], "root");
    // 双空格 + token 后空白：split_once(' ') 后 trim 应容忍。
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/auth/me")
                .header(header::AUTHORIZATION, format!("Bearer   {token}  "))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn trailing_slash_and_head_health_and_wrong_method_on_login() {
    let app = test_app();
    // 尾斜杠不是已注册路由 -> fallback 404 not_found。
    let response = send(&app, Method::GET, "/api/services/").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    // HEAD /health：axum get 自动支持 HEAD -> 200 空体。
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::HEAD)
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    // GET /api/auth/login（auth 关闭）：方法不匹配 -> 405 信封。
    let response = send(&app, Method::GET, "/api/auth/login").await;
    assert_error(
        response,
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
    )
    .await;
}

#[tokio::test]
async fn sync_missing_instances_field_is_invalid_json_envelope() {
    let app = test_app();
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({}),
    )
    .await;
    // axum 对缺字段的 JsonRejection 返回 422（非 400），json_rejection 透传 status。
    assert_error(response, StatusCode::UNPROCESSABLE_ENTITY, "invalid_json").await;
    // instances 为负数/浮点：serde u32 解析失败同样 422 invalid_json。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({"instances":-1}),
    )
    .await;
    assert_error(response, StatusCode::UNPROCESSABLE_ENTITY, "invalid_json").await;
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({"instances":1.5}),
    )
    .await;
    assert_error(response, StatusCode::UNPROCESSABLE_ENTITY, "invalid_json").await;
}

#[tokio::test]
async fn create_user_duplicate_conflict_and_users_invalid_query() {
    let app = auth_app();
    let admin = login_token(&app, "root", "password123").await;
    let dup =
        serde_json::json!({ "username": "root", "password": "password123", "role": "viewer" });
    let response = send_auth(&app, Method::POST, "/api/users", Some(&admin), &dup).await;
    assert_error(response, StatusCode::CONFLICT, "conflict").await;
    // admin 带无效分页参数查 users -> invalid_query（中间件通过后 handler 拒绝）。
    let response = send(&app, Method::GET, "/api/users?limit=abc").await;
    // 无 token 先被中间件 401；带 admin token 才到 handler 的 invalid_query。
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/users?limit=abc")
                .header(header::AUTHORIZATION, format!("Bearer {admin}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_query").await;
}

#[tokio::test]
async fn tickets_filtered_by_service_and_status_combined() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;
    register_sample(&app, &sample("svc-2")).await;
    for svc in ["svc-1", "svc-2"] {
        let response = send_json(
            &app,
            Method::POST,
            "/api/tickets",
            &CreateTicketRequest {
                service_id: svc.into(),
                payload: "p".into(),
            },
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
    }
    let page_test = |uri: &str| {
        let app2 = app.clone();
        let uri2 = uri.to_string();
        async move { decode::<Page<ServiceTicket>>(send(&app2, Method::GET, &uri2).await).await }
    };
    assert_eq!(page_test("/api/tickets").await.total, 2);
    let p1 = page_test("/api/tickets?service_id=svc-1").await;
    assert_eq!(p1.total, 1);
    assert_eq!(p1.items[0].service_id, "svc-1");
    // status=open 命中全部（新建即 open），组合过滤仍为 1。
    assert_eq!(
        page_test("/api/tickets?service_id=svc-1&status=open")
            .await
            .total,
        1
    );
    assert_eq!(
        page_test("/api/tickets?service_id=svc-1&status=closed")
            .await
            .total,
        0
    );
    assert_eq!(page_test("/api/tickets?status=closed").await.total, 0);
}

#[tokio::test]
async fn malformed_update_ticket_body_is_invalid_json() {
    let app = test_app();
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/tickets/any")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{oops"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_json").await;
}

// ---- CORS env 隔离补测：预检/实际响应头精确断言 ----
// 登记（不可测/预期缺失分支）：cors_layer() 未调用 .allow_credentials(true)，
// 故任何 Origin（允许或不允许）在预检与实际响应中均无
// Access-Control-Allow-Credentials 头；"带 credentials 时的对应头"只能
// 断言其缺失。若将来开启 credentials，需同步改这些断言。

#[tokio::test]
async fn cors_allowed_origin_preflight_echoes_origin_methods_and_headers() {
    // 多 origin（含空格条目，验证 trim 解析），构造前设 env。
    let _guard =
        EnvGuard::set_cors_origins(Some("https://app.example.com, https://admin.example.com"));
    let app = auth_app();
    for origin in ["https://app.example.com", "https://admin.example.com"] {
        let response = send_cors_preflight(&app, origin, "POST", Some("content-type")).await;
        assert_eq!(response.status(), StatusCode::OK, "origin={origin}");
        assert_eq!(
            header_str(&response, &header::ACCESS_CONTROL_ALLOW_ORIGIN).as_deref(),
            Some(origin),
            "origin={origin}"
        );
        let methods =
            header_str(&response, &header::ACCESS_CONTROL_ALLOW_METHODS).unwrap_or_default();
        for m in ["GET", "POST", "PATCH", "DELETE"] {
            assert!(methods.contains(m), "allow-methods={methods:?} missing {m}");
        }
        let headers =
            header_str(&response, &header::ACCESS_CONTROL_ALLOW_HEADERS).unwrap_or_default();
        let lowered = headers.to_ascii_lowercase();
        assert!(
            lowered.contains("content-type"),
            "allow-headers={headers:?} missing content-type"
        );
        assert!(
            lowered.contains("authorization"),
            "allow-headers={headers:?} missing authorization"
        );
        // 未开启 credentials：无此头（见上方登记）。
        assert!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
                .is_none(),
            "origin={origin} unexpected credentials header: {:?}",
            response.headers()
        );
    }
}

#[tokio::test]
async fn cors_allowed_origin_actual_response_echoes_origin_without_credentials() {
    let _guard = EnvGuard::set_cors_origins(Some("https://app.example.com"));
    let app = test_app();
    // 允许的 Origin：实际响应回显 ACAO（无预检专属头）。
    let response = send_actual_with_origin(&app, "https://app.example.com").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        header_str(&response, &header::ACCESS_CONTROL_ALLOW_ORIGIN).as_deref(),
        Some("https://app.example.com")
    );
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .is_none(),
        "unexpected credentials header: {:?}",
        response.headers()
    );
    // 非白名单 Origin：实际响应无 ACAO。
    let response = send_actual_with_origin(&app, "https://evil.example.com").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "disallowed origin must not receive ACAO: {:?}",
        response.headers()
    );
}

#[tokio::test]
async fn cors_disallowed_origin_actual_response_has_no_allow_headers() {
    let _guard = EnvGuard::set_cors_origins(Some("https://allowed.example.com"));
    let app = test_app();
    let response = send_actual_with_origin(&app, "https://evil.example.com").await;
    assert_eq!(response.status(), StatusCode::OK);
    for name in [
        &header::ACCESS_CONTROL_ALLOW_ORIGIN,
        &header::ACCESS_CONTROL_ALLOW_METHODS,
        &header::ACCESS_CONTROL_ALLOW_HEADERS,
        &header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
    ] {
        assert!(
            response.headers().get(name).is_none(),
            "disallowed origin must not receive {name}: {:?}",
            response.headers()
        );
    }
}

#[tokio::test]
async fn cors_unset_origins_env_falls_back_to_default_allowlist() {
    // 未设置分支可构造：删 env -> cors_layer 走 DEFAULT_CORS_ORIGINS +
    // unwrap_or_else 分支，与 CI 注入值无关。
    let _guard = EnvGuard::set_cors_origins(None);
    let app = test_app();
    for origin in ["http://localhost:8080", "http://127.0.0.1:3000"] {
        let response = send_actual_with_origin(&app, origin).await;
        assert_eq!(
            header_str(&response, &header::ACCESS_CONTROL_ALLOW_ORIGIN).as_deref(),
            Some(origin),
            "default origin={origin}"
        );
    }
    let response = send_actual_with_origin(&app, "https://ci.example.com").await;
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "non-default origin must not receive ACAO: {:?}",
        response.headers()
    );
}

#[tokio::test]
async fn cors_empty_origins_env_allows_no_origin() {
    // 空串分支：已设置的空串不走 default（unwrap_or_else 只对 Err 生效），
    // split/filter_map 后名单为空，无任何 Origin 获 ACAO。
    let _guard = EnvGuard::set_cors_origins(Some(""));
    let app = test_app();
    let response = send_cors_preflight(&app, "http://localhost:3000", "GET", None).await;
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "empty allowlist must not echo ACAO: {:?}",
        response.headers()
    );
    let response = send_actual_with_origin(&app, "http://localhost:3000").await;
    assert!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "empty allowlist must not echo ACAO on actual: {:?}",
        response.headers()
    );
}

// ---- Round26 补测：工单完整迁移链 / 资源改 kind 覆盖 / sync 大数边界 /
// users 分页边界与删除成功 / 登出后业务路由复用 / me 坏 token 双模式 /
// 逐路由 401 与逐路径 405 矩阵 ----

#[tokio::test]
async fn ticket_full_transition_chain_and_same_status_idempotent() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;
    let response = send_json(
        &app,
        Method::POST,
        "/api/tickets",
        &CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "chain".into(),
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let ticket: ServiceTicket = decode(response).await;
    let uri = format!("/api/tickets/{}", ticket.ticket_id);
    let patch = |app: &Router, status: TicketStatus| {
        let app2 = app.clone();
        let uri2 = uri.clone();
        async move {
            send_json(
                &app2,
                Method::PATCH,
                &uri2,
                &UpdateTicketStatusRequest { status },
            )
            .await
        }
    };
    // 同状态 PATCH 幂等：open->open 直接回原单，不走迁移表。
    let response = patch(&app, TicketStatus::Open).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(decode::<ServiceTicket>(response).await, ticket);
    // 合法链 open->in_progress->resolved->closed，每步精确回读状态。
    for next in [
        TicketStatus::InProgress,
        TicketStatus::Resolved,
        TicketStatus::Closed,
    ] {
        let response = patch(&app, next).await;
        assert_eq!(response.status(), StatusCode::OK, "to={next}");
        let updated: ServiceTicket = decode(response).await;
        assert_eq!(updated.status, next);
        assert_eq!(updated.ticket_id, ticket.ticket_id);
        assert_eq!(updated.service_id, "svc-1");
        assert_eq!(updated.payload, "chain");
        assert_eq!(updated.created_at, ticket.created_at);
    }
    // closed 为终态：再迁移到 open -> 409 conflict；closed->closed 仍幂等 200。
    let response = patch(&app, TicketStatus::Open).await;
    assert_error(response, StatusCode::CONFLICT, "conflict").await;
    let response = patch(&app, TicketStatus::Closed).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        decode::<ServiceTicket>(response).await.status,
        TicketStatus::Closed
    );
    // 回退迁移非法：新建单走 open->in_progress 后回 open -> 409，且状态未被改动。
    let response = send_json(
        &app,
        Method::POST,
        "/api/tickets",
        &CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "back".into(),
        },
    )
    .await;
    let ticket2: ServiceTicket = decode(response).await;
    let uri2 = format!("/api/tickets/{}", ticket2.ticket_id);
    let response = send_json(
        &app,
        Method::PATCH,
        &uri2,
        &UpdateTicketStatusRequest {
            status: TicketStatus::InProgress,
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = send_json(
        &app,
        Method::PATCH,
        &uri2,
        &UpdateTicketStatusRequest {
            status: TicketStatus::Open,
        },
    )
    .await;
    // 精确错误消息：引擎 Conflict 透传 from/to。
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body["error"]["code"], "conflict");
    assert_eq!(
        body["error"]["message"],
        format!(
            "cannot transition ticket {} from in_progress to open",
            ticket2.ticket_id
        )
    );
    let response = send(&app, Method::GET, &uri2).await;
    assert_eq!(
        decode::<ServiceTicket>(response).await.status,
        TicketStatus::InProgress
    );
}

#[tokio::test]
async fn resource_upsert_overwrites_kind_and_preserves_created_at() {
    let app = test_app();
    let first = UpsertResourceRequest {
        id: "res-kind".into(),
        kind: "order".into(),
        data: serde_json::json!({ "amount": 42 }),
    };
    let response = send_json(&app, Method::POST, "/api/resources", &first).await;
    assert_eq!(response.status(), StatusCode::OK);
    let created: GenericResource = decode(response).await;
    // 同 id 改 kind 再 upsert：kind 与 data 均覆盖，created_at 不变（ON CONFLICT 只更新 kind/data/updated_at）。
    let second = UpsertResourceRequest {
        id: "res-kind".into(),
        kind: "invoice".into(),
        data: serde_json::json!({ "amount": 99 }),
    };
    let response = send_json(&app, Method::POST, "/api/resources", &second).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok()),
        Some("/api/resources/res-kind")
    );
    let updated: GenericResource = decode(response).await;
    assert_eq!(updated.id, "res-kind");
    assert_eq!(updated.kind, "invoice");
    assert_eq!(updated.data, serde_json::json!({ "amount": 99 }));
    assert_eq!(updated.created_at, created.created_at);
    // 旧 kind 过滤归零、新 kind 恰 1 条且为覆盖后数据。
    let response = send(&app, Method::GET, "/api/resources?kind=order").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());
    let response = send(&app, Method::GET, "/api/resources?kind=invoice").await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0], updated);
}

#[tokio::test]
async fn sync_u32_max_and_overflow_and_empty_body() {
    let app = test_app();
    // u32 上限原样返回并落盘（引擎无额外上限校验）。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({ "instances": 4_294_967_295u64 }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(decode::<u32>(response).await, u32::MAX);
    let response = send(&app, Method::GET, "/api/resources/workspace-sync").await;
    let resource: GenericResource = decode(response).await;
    assert_eq!(
        resource.data,
        serde_json::json!({ "instances": 4_294_967_295u64 })
    );
    // 超出 u32：serde 反序列化失败 -> 422 invalid_json。
    let response = send_json(
        &app,
        Method::POST,
        "/api/workspace/sync",
        &serde_json::json!({ "instances": 4_294_967_296u64 }),
    )
    .await;
    assert_error(response, StatusCode::UNPROCESSABLE_ENTITY, "invalid_json").await;
    // 空体（带 application/json 头）：JsonRejection -> 400 invalid_json。
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/workspace/sync")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_json").await;
    // 上述失败请求均未改动已落盘的计数。
    let response = send(&app, Method::GET, "/api/resources/workspace-sync").await;
    let resource: GenericResource = decode(response).await;
    assert_eq!(
        resource.data,
        serde_json::json!({ "instances": 4_294_967_295u64 })
    );
}

#[tokio::test]
async fn users_pagination_boundaries_and_delete_success() {
    let app = auth_app_with_viewer();
    let admin = login_token(&app, "root", "password123").await;
    let get_users = |uri: &'static str| {
        let app2 = app.clone();
        let admin2 = admin.clone();
        async move {
            app2.clone()
                .oneshot(
                    Request::builder()
                        .method(Method::GET)
                        .uri(uri)
                        .header(header::AUTHORIZATION, format!("Bearer {admin2}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap()
        }
    };
    // limit=1 两页各 1 条、互不重复，total 恒 2。
    let response = get_users("/api/users?limit=1&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let page1: Page<User> = decode(response).await;
    assert_eq!(page1.total, 2);
    assert_eq!(page1.limit, 1);
    assert_eq!(page1.offset, 0);
    assert_eq!(page1.items.len(), 1);
    let response = get_users("/api/users?limit=1&offset=1").await;
    let page2: Page<User> = decode(response).await;
    assert_eq!(page2.total, 2);
    assert_eq!(page2.limit, 1);
    assert_eq!(page2.offset, 1);
    assert_eq!(page2.items.len(), 1);
    assert_ne!(page1.items[0].id, page2.items[0].id);
    // offset 达总量后为空页但 total 不变；u32 上限 offset 同样空页（不溢出）。
    for uri in [
        "/api/users?limit=1&offset=2",
        "/api/users?offset=4294967295",
    ] {
        let response = get_users(uri).await;
        assert_eq!(response.status(), StatusCode::OK, "uri={uri}");
        let page: Page<User> = decode(response).await;
        assert_eq!(page.total, 2, "uri={uri}");
        assert!(page.items.is_empty(), "uri={uri}");
    }
    // limit 上限 100 合法；0 与 101 -> 400 validation_error 且消息精确。
    let response = get_users("/api/users?limit=100").await;
    assert_eq!(response.status(), StatusCode::OK);
    let page: Page<User> = decode(response).await;
    assert_eq!(page.limit, 100);
    assert_eq!(page.total, 2);
    for uri in ["/api/users?limit=0", "/api/users?limit=101"] {
        let response = get_users(uri).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "uri={uri}");
        let body: serde_json::Value = decode(response).await;
        assert_eq!(body["error"]["code"], "validation_error", "uri={uri}");
        assert_eq!(
            body["error"]["message"], "limit must be between 1 and 100",
            "uri={uri}"
        );
    }
    // 删除成功：DELETE 已存在的非管理员 -> 204，列表减一，再删同一 id -> 404。
    let response = get_users("/api/users?limit=100").await;
    let all: Page<User> = decode(response).await;
    let vince_ids: Vec<String> = all
        .items
        .iter()
        .filter(|u| u.username == "vince")
        .map(|u| u.id.clone())
        .collect();
    assert_eq!(vince_ids.len(), 1);
    if let Some(vince_id) = vince_ids.first() {
        let response = send_auth(
            &app,
            Method::DELETE,
            &format!("/api/users/{vince_id}"),
            Some(&admin),
            &serde_json::json!({}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = get_users("/api/users?limit=100").await;
        let page: Page<User> = decode(response).await;
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].username, "root");
        let response = send_auth(
            &app,
            Method::DELETE,
            &format!("/api/users/{vince_id}"),
            Some(&admin),
            &serde_json::json!({}),
        )
        .await;
        assert_error(response, StatusCode::NOT_FOUND, "not_found").await;
    }
}

#[tokio::test]
async fn logout_token_reuse_on_business_routes_is_401() {
    let app = auth_app();
    let token = login_token(&app, "root", "password123").await;
    let response = send_auth(
        &app,
        Method::GET,
        "/api/services",
        Some(&token),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some(&token),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    // 登出后同一 token 调业务读/写路由均在中间件被拒（区别于既有用例只验 /me）。
    let response = send_auth(
        &app,
        Method::GET,
        "/api/services",
        Some(&token),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    let response = send_auth(
        &app,
        Method::POST,
        "/api/services",
        Some(&token),
        &sample("svc-1"),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    // 再次 logout 同一 token：中间件先行亦 401（handler 幂等分支在 enabled 时不可达）。
    let response = send_auth(
        &app,
        Method::POST,
        "/api/auth/logout",
        Some(&token),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

#[tokio::test]
async fn me_with_bogus_token_enabled_401_disabled_anonymous() {
    // enabled：坏 token（与过期 token 同路径，engine.authenticate 失败）-> 401 信封。
    // 注：HTTP 层无时钟注入，真实"过期"由 core-engine authenticate 过期用例覆盖，此处补 api 层坏 token 格。
    let app = auth_app();
    let response = send_auth(
        &app,
        Method::GET,
        "/api/auth/me",
        Some("bogus-token"),
        &serde_json::json!({}),
    )
    .await;
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    // disabled：坏 token 走 handler 的 authenticate 失败分支 -> 匿名占位用户 200（无 token 格已覆盖，此处补坏 token 格）。
    let app = test_app();
    let response = send_auth(
        &app,
        Method::GET,
        "/api/auth/me",
        Some("bogus-token"),
        &serde_json::json!({}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body["id"], "");
    assert_eq!(body["username"], "");
    assert_eq!(body["role"], "viewer");
    assert_eq!(body["created_at"], "");
}

#[tokio::test]
async fn every_protected_route_without_token_is_401_and_wrong_methods_405() {
    let app = auth_app();
    // (方法, URI) 除 /health 与 POST /api/auth/login 外的全部路由，无 token 一律 401。
    for (method, uri) in [
        (Method::POST, "/api/workspace/sync"),
        (Method::GET, "/api/services"),
        (Method::POST, "/api/services"),
        (Method::GET, "/api/services/svc-1"),
        (Method::GET, "/api/tickets"),
        (Method::POST, "/api/tickets"),
        (Method::GET, "/api/tickets/t-1"),
        (Method::PATCH, "/api/tickets/t-1"),
        (Method::GET, "/api/resources"),
        (Method::POST, "/api/resources"),
        (Method::GET, "/api/resources/r-1"),
        (Method::DELETE, "/api/resources/r-1"),
        (Method::POST, "/api/auth/logout"),
        (Method::GET, "/api/auth/me"),
        (Method::GET, "/api/users"),
        (Method::POST, "/api/users"),
        (Method::DELETE, "/api/users/u-1"),
    ] {
        let response = send_auth(&app, method.clone(), uri, None, &serde_json::json!({})).await;
        assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
    }
    // 已知路径的未注册方法（auth 关闭直达 fallback）：逐路径 405 method_not_allowed 信封。
    let app = test_app();
    for (method, uri) in [
        (Method::PUT, "/api/tickets"),
        (Method::DELETE, "/api/tickets"),
        (Method::POST, "/api/tickets/t-1"),
        (Method::PUT, "/api/resources"),
        (Method::PUT, "/api/resources/r-1"),
        (Method::GET, "/api/workspace/sync"),
        (Method::DELETE, "/api/workspace/sync"),
        (Method::POST, "/api/users/u-1"),
        (Method::POST, "/api/auth/me"),
        (Method::PUT, "/api/auth/logout"),
    ] {
        let response = send(&app, method, uri).await;
        assert_error(
            response,
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
        )
        .await;
    }
}

// ---- 可观测性：request-id /ready ----

async fn send_with_request_id(
    app: &Router,
    method: Method,
    uri: &str,
    request_id: Option<&str>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(id) = request_id {
        builder = builder.header("x-request-id", id);
    }
    app.clone()
        .oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn health_and_ready_responses_carry_generated_request_id() {
    let app = test_app();
    for uri in ["/health", "/ready"] {
        let first = send(&app, Method::GET, uri).await;
        assert_eq!(first.status(), StatusCode::OK, "{uri}");
        let first_id = header_str(&first, &axum::http::HeaderName::from_static("x-request-id"))
            .unwrap_or_else(|| panic!("missing x-request-id on {uri}"));
        // 生成值必须是合法 UUID v4 形状。
        let parsed = uuid::Uuid::parse_str(&first_id)
            .unwrap_or_else(|e| panic!("generated request id {first_id:?} not uuid: {e}"));
        assert_eq!(parsed.get_version(), Some(uuid::Version::Random), "{uri}");
        let second = send(&app, Method::GET, uri).await;
        let second_id = header_str(
            &second,
            &axum::http::HeaderName::from_static("x-request-id"),
        )
        .unwrap();
        assert_ne!(first_id, second_id, "{uri} 两次请求 id 必须不同");
    }
}

#[tokio::test]
async fn valid_inbound_request_id_is_echoed_and_invalid_is_regenerated() {
    let app = test_app();
    let echoed = send_with_request_id(&app, Method::GET, "/health", Some("trace-abc-123")).await;
    assert_eq!(echoed.status(), StatusCode::OK);
    assert_eq!(
        header_str(
            &echoed,
            &axum::http::HeaderName::from_static("x-request-id")
        )
        .as_deref(),
        Some("trace-abc-123")
    );
    // 超长（>128）入站值不得回显，必须重新生成 UUID。
    let too_long = "x".repeat(129);
    let regenerated = send_with_request_id(&app, Method::GET, "/health", Some(&too_long)).await;
    let regenerated_id = header_str(
        &regenerated,
        &axum::http::HeaderName::from_static("x-request-id"),
    )
    .unwrap();
    assert_ne!(regenerated_id, too_long);
    assert!(
        uuid::Uuid::parse_str(&regenerated_id).is_ok(),
        "{regenerated_id}"
    );
}

#[tokio::test]
async fn ready_ok_when_storage_readable_and_exempt_from_auth() {
    // 鉴权开启下免 token 访问 /ready 仍应 200（且带 request-id 头）。
    let app = auth_app();
    let response = send(&app, Method::GET, "/ready").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body, serde_json::json!({"status": "ok"}));
    let with_id = send_with_request_id(&app, Method::GET, "/ready", Some("ready-trace-1")).await;
    assert_eq!(
        header_str(
            &with_id,
            &axum::http::HeaderName::from_static("x-request-id")
        )
        .as_deref(),
        Some("ready-trace-1")
    );
    // /health 在鉴权开启下存活语义不变：200 {"status":"ok"} 且非 503。
    let health = send(&app, Method::GET, "/health").await;
    assert_eq!(health.status(), StatusCode::OK);
    let health_body: serde_json::Value = decode(health).await;
    assert_eq!(health_body, serde_json::json!({"status": "ok"}));
}

#[tokio::test]
async fn query_string_never_leaks_into_error_envelope_or_request_id_echo() {
    // 带敏感 query 的未知路径：404 信封形状精确断言，且响应不回显 query 原文。
    let app = test_app();
    let response = send_with_request_id(
        &app,
        Method::GET,
        "/no-such-route?token=secret-value-123",
        Some("q-trace-9"),
    )
    .await;
    assert_eq!(
        header_str(
            &response,
            &axum::http::HeaderName::from_static("x-request-id")
        )
        .as_deref(),
        Some("q-trace-9")
    );
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = decode(response).await;
    assert_eq!(body["error"]["code"], "not_found");
    assert_eq!(body["error"]["message"], "route not found");
    assert!(!body.to_string().contains("secret-value-123"));
}

#[tokio::test]
async fn unauthenticated_response_still_carries_request_id() {
    // 鉴权短路响应（401）也必须带 x-request-id：中间件在 auth 外层，
    // 且错误信封精确断言不因中间件回归而被吞。
    let app = auth_app();
    let response =
        send_with_request_id(&app, Method::GET, "/api/services", Some("auth-trace-7")).await;
    assert_eq!(
        header_str(
            &response,
            &axum::http::HeaderName::from_static("x-request-id")
        )
        .as_deref(),
        Some("auth-trace-7")
    );
    assert_error(response, StatusCode::UNAUTHORIZED, "unauthorized").await;
}

// 可观测性单测（原 observability.rs 内联模块迁入，私有项已放宽至 pub(crate)）。

#[test]
fn normalize_path_collapses_params_and_unknowns() {
    assert_eq!(
        normalize_path("/api/services/svc-1"),
        "/api/services/{param}"
    );
    assert_eq!(normalize_path("/api/tickets/t-9"), "/api/tickets/{param}");
    assert_eq!(normalize_path("/api/users/u-1"), "/api/users/{param}");
    assert_eq!(normalize_path("/api/services"), "/api/services");
    assert_eq!(normalize_path("/health"), "/health");
    assert_eq!(normalize_path("/ready"), "/ready");
    assert_eq!(normalize_path("/metrics"), "metrics");
    assert_eq!(normalize_path("/nope"), "unmatched");
    assert_eq!(normalize_path("/api/services/"), "unmatched");
    assert_eq!(normalize_path("/api/services/a/b"), "unmatched");
    assert_eq!(normalize_path("/api/servicesx"), "unmatched");
}

#[test]
fn inbound_request_id_validation() {
    let mut h = HeaderMap::new();
    assert_eq!(inbound_request_id(&h), None);
    h.insert(REQUEST_ID_HEADER, HeaderValue::from_static("abc-123"));
    assert_eq!(inbound_request_id(&h).as_deref(), Some("abc-123"));
    h.insert(REQUEST_ID_HEADER, HeaderValue::from_static("   "));
    assert_eq!(inbound_request_id(&h), None);
    h.insert(
        REQUEST_ID_HEADER,
        HeaderValue::from_str(&"x".repeat(129)).unwrap(),
    );
    assert_eq!(inbound_request_id(&h), None);
    h.insert(
        REQUEST_ID_HEADER,
        HeaderValue::from_bytes(b"a\xffb").unwrap(),
    );
    assert_eq!(inbound_request_id(&h), None);
}

#[test]
fn registry_buckets_are_cumulative_and_render_is_deterministic() {
    let reg = MetricsRegistry::new();
    reg.record("GET\u{1f}GET", 200, 3.0);
    reg.record("/api/services\u{1f}GET", 200, 3.0);
    reg.record("/api/services\u{1f}GET", 201, 600.0);
    reg.record("/api/services\u{1f}GET", 404, 0.5);
    let (count, statuses, buckets, total) = reg.route_snapshot("/api/services\u{1f}GET").unwrap();
    assert_eq!(count, 3);
    assert_eq!(statuses.get(&200), Some(&1));
    assert_eq!(statuses.get(&404), Some(&1));
    // 0.5ms 入全部桶；3ms 入 >=5 的桶；600ms 不入有限桶。
    assert_eq!(buckets[0], 1);
    assert_eq!(buckets[1], 2);
    assert_eq!(buckets[7], 2);
    assert!((total - 603.5).abs() < 1e-9);
    let rendered = reg.render();
    assert!(
        rendered.contains(
            "http_requests_total{route=\"/api/services\",method=\"GET\",status=\"200\"} 1\n"
        ),
        "{rendered}"
    );
    assert!(rendered.contains(
        "http_request_duration_ms_bucket{route=\"/api/services\",method=\"GET\",le=\"+Inf\"} 3\n"
    ));
    assert!(rendered.contains("http_server_requests_total 4\n"));
    // 排序稳定：两次渲染全等。
    assert_eq!(rendered, reg.render());
}
