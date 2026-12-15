mod auth;
mod error;
mod handlers;
mod observability;

pub use observability::MetricsRegistry;

pub use auth::UserParams;
pub use error::ApiError;
pub use handlers::{ResourceParams, ServiceParams, SyncCountRequest, TicketParams};

pub(crate) use auth::{auth_middleware, create_user, delete_user, list_users, login, logout, me};
#[cfg(test)]
pub(crate) use auth::{
    bearer_token, bearer_token_header, is_auth_logout_path, is_users_path, is_write_method,
    login_client_ip,
};
pub(crate) use handlers::health;
#[cfg(test)]
pub(crate) use handlers::parse_ticket_status;
pub(crate) use handlers::readiness;
pub(crate) use handlers::{
    create_ticket, delete_resource, get_resource, get_service, get_ticket, list_resources,
    list_services, list_tickets, method_not_allowed, register_service, route_not_found, sync_count,
    update_ticket, upsert_resource,
};

use axum::{
    http::{header, HeaderValue, Method},
    middleware,
    routing::{delete, get, post},
    Router,
};
use core_engine::CoreEngine;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};

// 测试模块通过 `super::*` 使用以下名称（保留原字面引用面）。
#[cfg(test)]
pub(crate) use axum::{
    extract::connect_info::ConnectInfo,
    http::{HeaderMap, StatusCode},
    response::Response,
};
#[cfg(test)]
pub(crate) use serde::Serialize;
#[cfg(test)]
pub(crate) use shared_types::{
    CreateTicketRequest, GenericResource, Page, ServiceItem, ServiceTicket, TicketStatus,
    UpdateTicketStatusRequest, UpsertResourceRequest, User,
};
#[cfg(test)]
pub(crate) use std::net::SocketAddr;

const DEFAULT_CORS_ORIGINS: &str =
    "http://localhost:8080,http://127.0.0.1:8080,http://localhost:3000,http://127.0.0.1:3000";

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
    pub(crate) engine: Arc<Mutex<CoreEngine>>,
    pub(crate) auth: AuthConfig,
    pub(crate) login_limiter: Arc<LoginRateLimiter>,
    pub(crate) metrics: MetricsRegistry,
}

impl AppState {
    /// 等价 `enabled = true`。
    pub fn new(engine: CoreEngine) -> Self {
        Self::with_auth(engine, AuthConfig { enabled: true })
    }

    /// 指定鉴权配置。
    pub fn with_auth(engine: CoreEngine, auth: AuthConfig) -> Self {
        Self::with_login_limiter_and_metrics(
            engine,
            auth,
            Arc::new(LoginRateLimiter::default()),
            MetricsRegistry::new(),
        )
    }

    /// 指定鉴权配置与登录限流器（窗口/阈值可注入，供测试在不等待真实时间窗下覆盖恢复路径）。
    pub fn with_login_limiter(
        engine: CoreEngine,
        auth: AuthConfig,
        login_limiter: Arc<LoginRateLimiter>,
    ) -> Self {
        Self::with_login_limiter_and_metrics(engine, auth, login_limiter, MetricsRegistry::new())
    }

    /// 指定鉴权配置、登录限流器与指标注册表（保持同一注册表跨多 router 复用时注入快照句柄）。
    pub fn with_login_limiter_and_metrics(
        engine: CoreEngine,
        auth: AuthConfig,
        login_limiter: Arc<LoginRateLimiter>,
        metrics: MetricsRegistry,
    ) -> Self {
        Self {
            engine: Arc::new(Mutex::new(engine)),
            auth,
            login_limiter,
            metrics,
        }
    }
}

/// 登录失败限流的默认阈值：同一维度 5 分钟内失败满 10 次即拒绝后续尝试。
pub const LOGIN_MAX_FAILURES: u32 = 10;
/// 登录失败限流的默认时间窗。
pub const LOGIN_WINDOW: Duration = Duration::from_secs(5 * 60);

#[derive(Debug)]
struct FailureWindow {
    count: u32,
    window_start: Instant,
}

/// 进程内登录失败限流（按 `来源 IP + 用户名` 维度）。
///
/// 局限：仅本进程有效（多实例部署时各实例独立计数，重启清零）；
/// 判定必须在 PBKDF2 之前执行，使被限流请求不消耗密码哈希 CPU。
/// 状态放在 `AppState` 而非 `CoreEngine`，内存计数不进入 DB 引擎。
/// 映射随不同维度增长，靠超阈值时清理已过窗条目兜底（非严格上限）。
#[derive(Debug)]
pub struct LoginRateLimiter {
    failures: Mutex<HashMap<String, FailureWindow>>,
    max_failures: u32,
    window: Duration,
}

impl Default for LoginRateLimiter {
    fn default() -> Self {
        Self::new(LOGIN_MAX_FAILURES, LOGIN_WINDOW)
    }
}

impl LoginRateLimiter {
    pub fn new(max_failures: u32, window: Duration) -> Self {
        Self {
            failures: Mutex::new(HashMap::new()),
            max_failures,
            window,
        }
    }

    fn is_allowed(&self, key: &str) -> bool {
        self.is_allowed_at(key, Instant::now())
    }

    fn is_allowed_at(&self, key: &str, now: Instant) -> bool {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        match failures.get_mut(key) {
            Some(entry) if now.duration_since(entry.window_start) < self.window => {
                entry.count < self.max_failures
            }
            Some(entry) => {
                entry.count = 0;
                entry.window_start = now;
                true
            }
            None => true,
        }
    }

    fn record_failure(&self, key: &str) {
        self.record_failure_at(key, Instant::now());
    }

    fn record_failure_at(&self, key: &str, now: Instant) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        if failures.len() > 1024 {
            failures.retain(|_, entry| now.duration_since(entry.window_start) < self.window);
        }
        match failures.get_mut(key) {
            Some(entry) if now.duration_since(entry.window_start) < self.window => {
                entry.count = entry.count.saturating_add(1);
            }
            Some(entry) => {
                entry.count = 1;
                entry.window_start = now;
            }
            None => {
                failures.insert(
                    key.to_string(),
                    FailureWindow {
                        count: 1,
                        window_start: now,
                    },
                );
            }
        }
    }

    fn record_success(&self, key: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        failures.remove(key);
    }
}

pub fn create_router(state: AppState) -> Router {
    // observability 需完整 Router 匹配后再计数：先建带状态的内层 router，
    // 再用 from_fn_with_state 包裹 metrics 状态（路由在 observability 内层）。
    let metrics = state.metrics.clone();
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .route("/metrics", get(observability::metrics_handler))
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
        .layer(middleware::from_fn(observability::observability_middleware))
        .layer(axum::Extension(metrics))
        .with_state(state)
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
mod tests;
