pub(super) use super::*;
pub(super) use crate::observability::{inbound_request_id, normalize_path, REQUEST_ID_HEADER};
pub(super) use axum::body::{to_bytes, Body};
pub(super) use axum::http::HeaderValue;
pub(super) use axum::http::Request;
pub(super) use core_engine::hash_password_with_iterations;
pub(super) use serde::de::DeserializeOwned;
pub(super) use shared_types::ServiceStatus;
pub(super) use tower::ServiceExt;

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

mod auth_routes;
mod services;
