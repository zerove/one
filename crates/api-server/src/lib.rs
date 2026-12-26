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
use std::net::IpAddr;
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
    CreateTicketRequest, TicketStatus, UpdateTicketStatusRequest, UpsertResourceRequest,
};
pub(crate) use shared_types::{GenericResource, Page, ServiceItem, ServiceTicket, User};
#[cfg(test)]
pub(crate) use std::net::SocketAddr;

const DEFAULT_CORS_ORIGINS: &str =
    "http://localhost:8080,http://127.0.0.1:8080,http://localhost:3000,http://127.0.0.1:3000";

/// 鉴权配置。
#[derive(Clone, Debug)]
pub struct AuthConfig {
    /// 是否启用鉴权。`enabled == true` 时除轻量免鉴权路径外所有路由要求
    /// `Authorization: Bearer <token>`；`enabled == false` 全部放行。
    pub enabled: bool,
    /// 可信反向代理 IP 列表。只有直连对端 IP 命中该列表时才采信
    /// `X-Forwarded-For` / `X-Real-IP`；默认为空，即不信任任何转发头，
    /// 防止客户端伪造来源 IP 绕过登录限流或嫁祸其他 IP。
    pub trusted_proxies: Vec<IpAddr>,
}

impl Default for AuthConfig {
    /// 默认 `enabled = env AUTH_ENABLED != "0"`；
    /// `trusted_proxies` 来自 `TRUSTED_PROXIES`（逗号分隔的 IP 列表）。
    fn default() -> Self {
        let enabled = std::env::var("AUTH_ENABLED")
            .map(|value| value != "0")
            .unwrap_or(true);
        let trusted_proxies = std::env::var("TRUSTED_PROXIES")
            .map(|value| parse_trusted_proxies(&value))
            .unwrap_or_default();
        Self {
            enabled,
            trusted_proxies,
        }
    }
}

/// 解析逗号分隔的可信代理 IP 列表；空白项与非法 IP 静默忽略。
pub(crate) fn parse_trusted_proxies(raw: &str) -> Vec<IpAddr> {
    raw.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .filter_map(|item| item.parse::<IpAddr>().ok())
        .collect()
}

fn list_cache_ttl_from_env() -> Duration {
    const DEFAULT_SECS: u64 = 3;
    const MAX_SECS: u64 = 300;
    match std::env::var("LIST_CACHE_TTL_SECS") {
        Ok(v) => match v.trim().parse::<u64>() {
            Ok(0) => Duration::from_secs(DEFAULT_SECS),
            Ok(n) => Duration::from_secs(n.min(MAX_SECS)),
            Err(_) => Duration::from_secs(DEFAULT_SECS),
        },
        Err(_) => Duration::from_secs(DEFAULT_SECS),
    }
}

fn list_cache_capacity_from_env() -> usize {
    const DEFAULT: usize = 256;
    const MAX: usize = 10_000;
    match std::env::var("LIST_CACHE_CAPACITY") {
        Ok(v) => match v.trim().parse::<usize>() {
            Ok(0) => DEFAULT,
            Ok(n) => n.min(MAX),
            Err(_) => DEFAULT,
        },
        Err(_) => DEFAULT,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct CachedAuth {
    pub(crate) user: User,
    pub(crate) expires_at: String,
}

#[derive(Debug, Default)]
pub(crate) struct AuthTokenCache {
    entries: Mutex<HashMap<String, CachedAuth>>,
}

impl AuthTokenCache {
    pub(crate) fn get(&self, token: &str, now: &str) -> Option<User> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let cached = entries.get(token)?;
        if cached.expires_at.as_str() <= now {
            return None;
        }
        Some(cached.user.clone())
    }

    pub(crate) fn insert(&self, token: String, user: User, expires_at: String) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.len() >= 4096 {
            entries.clear();
        }
        entries.insert(token, CachedAuth { user, expires_at });
    }

    pub(crate) fn remove(&self, token: &str) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.remove(token);
    }

    pub(crate) fn remove_user(&self, user_id: &str) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.retain(|_, cached| cached.user.id != user_id);
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ServicesListCacheEntry {
    pub(crate) at: Instant,
    pub(crate) page: Page<ServiceItem>,
}

#[derive(Debug, Default)]
pub(crate) struct ServicesListCache {
    entries: Mutex<HashMap<String, ServicesListCacheEntry>>,
}

impl ServicesListCache {
    pub(crate) fn get(&self, key: &str, ttl: Duration) -> Option<Page<ServiceItem>> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = entries.get(key)?;
        if entry.at.elapsed() > ttl {
            return None;
        }
        Some(entry.page.clone())
    }

    pub(crate) fn insert(
        &self,
        key: String,
        page: Page<ServiceItem>,
        capacity: usize,
        ttl: Duration,
    ) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.len() >= capacity.max(1) {
            entries.retain(|_, v| v.at.elapsed() <= ttl);
            if entries.len() >= capacity.max(1) {
                entries.clear();
            }
        }
        entries.insert(
            key,
            ServicesListCacheEntry {
                at: Instant::now(),
                page,
            },
        );
    }

    pub(crate) fn clear(&self) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.clear();
    }
}

#[derive(Clone, Debug)]
pub(crate) struct TicketsListCacheEntry {
    pub(crate) at: Instant,
    pub(crate) page: Page<ServiceTicket>,
}

#[derive(Debug, Default)]
pub(crate) struct TicketsListCache {
    entries: Mutex<HashMap<String, TicketsListCacheEntry>>,
}

impl TicketsListCache {
    pub(crate) fn get(&self, key: &str, ttl: Duration) -> Option<Page<ServiceTicket>> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = entries.get(key)?;
        if entry.at.elapsed() > ttl {
            return None;
        }
        Some(entry.page.clone())
    }

    pub(crate) fn insert(
        &self,
        key: String,
        page: Page<ServiceTicket>,
        capacity: usize,
        ttl: Duration,
    ) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.len() >= capacity.max(1) {
            entries.retain(|_, v| v.at.elapsed() <= ttl);
            if entries.len() >= capacity.max(1) {
                entries.clear();
            }
        }
        entries.insert(
            key,
            TicketsListCacheEntry {
                at: Instant::now(),
                page,
            },
        );
    }

    pub(crate) fn clear(&self) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.clear();
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ResourcesListCacheEntry {
    pub(crate) at: Instant,
    pub(crate) page: Page<GenericResource>,
}

#[derive(Debug, Default)]
pub(crate) struct ResourcesListCache {
    entries: Mutex<HashMap<String, ResourcesListCacheEntry>>,
}

impl ResourcesListCache {
    pub(crate) fn get(&self, key: &str, ttl: Duration) -> Option<Page<GenericResource>> {
        let entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let entry = entries.get(key)?;
        if entry.at.elapsed() > ttl {
            return None;
        }
        Some(entry.page.clone())
    }

    pub(crate) fn insert(
        &self,
        key: String,
        page: Page<GenericResource>,
        capacity: usize,
        ttl: Duration,
    ) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if entries.len() >= capacity.max(1) {
            entries.retain(|_, v| v.at.elapsed() <= ttl);
            if entries.len() >= capacity.max(1) {
                entries.clear();
            }
        }
        entries.insert(
            key,
            ResourcesListCacheEntry {
                at: Instant::now(),
                page,
            },
        );
    }

    pub(crate) fn clear(&self) {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        entries.clear();
    }
}

#[derive(Clone)]
pub struct AppState {
    pub(crate) engine: Arc<Mutex<CoreEngine>>,
    pub(crate) read_engines: Arc<Vec<Arc<Mutex<CoreEngine>>>>,
    pub(crate) read_rr: Arc<std::sync::atomic::AtomicUsize>,
    pub(crate) auth: AuthConfig,
    pub(crate) login_limiter: Arc<LoginRateLimiter>,
    pub(crate) metrics: MetricsRegistry,
    pub(crate) auth_cache: Arc<AuthTokenCache>,
    pub(crate) services_list_cache: Arc<ServicesListCache>,
    pub(crate) tickets_list_cache: Arc<TicketsListCache>,
    pub(crate) resources_list_cache: Arc<ResourcesListCache>,
    pub(crate) list_cache_ttl: Duration,
    pub(crate) list_cache_capacity: usize,
}

impl AppState {
    /// 等价 `enabled = true`。
    pub fn new(engine: CoreEngine) -> Self {
        Self::with_auth(
            engine,
            AuthConfig {
                enabled: true,
                ..AuthConfig::default()
            },
        )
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
        let engine = Arc::new(Mutex::new(engine));
        Self {
            read_engines: Arc::new(vec![Arc::clone(&engine)]),
            read_rr: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            engine,
            auth,
            login_limiter,
            metrics,
            auth_cache: Arc::new(AuthTokenCache::default()),
            services_list_cache: Arc::new(ServicesListCache::default()),
            tickets_list_cache: Arc::new(TicketsListCache::default()),
            resources_list_cache: Arc::new(ResourcesListCache::default()),
            list_cache_ttl: list_cache_ttl_from_env(),
            list_cache_capacity: list_cache_capacity_from_env(),
        }
    }

    /// 注入独立只读引擎连接池（同一数据库的多个连接）。未注入时读写共用同一把锁。
    pub fn with_read_engines(mut self, read_engines: Vec<CoreEngine>) -> Self {
        if !read_engines.is_empty() {
            self.read_engines = Arc::new(
                read_engines
                    .into_iter()
                    .map(|engine| Arc::new(Mutex::new(engine)))
                    .collect(),
            );
        }
        self
    }
}

/// 登录失败限流的默认阈值：同一维度 5 分钟内失败满 10 次即拒绝后续尝试。
pub const LOGIN_MAX_FAILURES: u32 = 10;
/// 登录失败限流的默认时间窗。
pub const LOGIN_WINDOW: Duration = Duration::from_secs(5 * 60);
/// 限流器最多跟踪的活跃 key 数（硬上限，防止伪造用户名/IP 撑爆内存）。
pub const LOGIN_MAX_TRACKED_KEYS: usize = 1024;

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
/// 映射有硬上限：满额时先清理过窗条目，仍满则淘汰最旧条目。
#[derive(Debug)]
pub struct LoginRateLimiter {
    failures: Mutex<HashMap<String, FailureWindow>>,
    max_failures: u32,
    window: Duration,
    max_entries: usize,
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
            max_entries: LOGIN_MAX_TRACKED_KEYS,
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
        if !failures.contains_key(key) && failures.len() >= self.max_entries {
            // 先回收已过期条目；若窗口内条目仍占满上限，淘汰最旧条目腾位。
            failures
                .retain(|_, entry| now.saturating_duration_since(entry.window_start) < self.window);
            while failures.len() >= self.max_entries {
                let oldest = failures
                    .iter()
                    .min_by(|(key_a, a), (key_b, b)| {
                        a.window_start
                            .cmp(&b.window_start)
                            .then_with(|| key_a.cmp(key_b))
                    })
                    .map(|(key, _)| key.clone());
                match oldest {
                    Some(oldest) => {
                        failures.remove(&oldest);
                    }
                    None => break,
                }
            }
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

#[cfg(test)]
mod cache_tests {
    use super::*;
    use shared_types::{Page, ServiceItem};

    fn page() -> Page<ServiceItem> {
        Page {
            items: vec![],
            total: 0,
            limit: 10,
            offset: 0,
        }
    }

    #[test]
    fn services_cache_insert_purges_expired_before_clear() {
        let cache = ServicesListCache::default();
        let ttl = Duration::from_millis(20);
        cache.insert("a".into(), page(), 2, ttl);
        std::thread::sleep(Duration::from_millis(30));
        // "a" is now expired; inserting "b" fits (no eviction triggered, len was 1).
        cache.insert("b".into(), page(), 2, ttl);
        // cache has {a(expired), b(fresh)}, capacity 2 reached on next insert.
        // should purge expired "a" and keep fresh "b".
        cache.insert("c".into(), page(), 2, ttl);
        assert!(cache.get("a", ttl).is_none());
        assert!(cache.get("b", Duration::from_secs(60)).is_some());
        assert!(cache.get("c", Duration::from_secs(60)).is_some());
    }
}
