//! 可观测性中间件：请求关联 ID、结构化请求日志与进程内计数指标。
//!
//! - 每请求注入 `x-request-id`（入站有合法值则透传，否则生成 UUID），
//!   响应回写同名头，日志走 `tracing` 的 `request_id` 字段与之对齐；
//! - 指标只按归一化路由（模板）、方法、状态码分桶，避免把裸路径/ID
//!   当标签导致基数爆炸；未知路径统一归 `unmatched`；
//! - `GET /metrics` 以 Prometheus 文本格式输出，鉴权开启时仍免鉴权
//!   （与 `/health` 同级），部署侧须靠网络边界隔离，勿直接暴露公网。
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};
use tracing::Instrument;

pub(crate) const REQUEST_ID_HEADER: &str = "x-request-id";

/// 请求关联 ID 类型化扩展：由 observability 中间件在最外层注入，
/// 后续处理器可经 `Extension<RequestId>` 取用（与响应头同值）。
#[derive(Debug, Clone)]
pub(crate) struct RequestId(pub(crate) String);

impl RequestId {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
pub(crate) const METRICS_PATH: &str = "/metrics";

/// 延迟直方图桶（毫秒，含 `+Inf` 由总数表达）。
const LATENCY_BUCKETS_MS: [f64; 8] = [1.0, 5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0];

#[derive(Debug, Default)]
struct RouteMetrics {
    count: u64,
    /// 各状态码计数。
    by_status: HashMap<u16, u64>,
    /// 累计桶计数（非负、单调），元素对应 `LATENCY_BUCKETS_MS`。
    buckets: [u64; 8],
    total_ms: f64,
}

#[derive(Debug, Default)]
struct Inner {
    routes: Mutex<HashMap<String, RouteMetrics>>,
}

/// 进程内指标注册表：随 `AppState` 共享，重启清零（多实例各一份）。
#[derive(Debug, Default, Clone)]
pub struct MetricsRegistry {
    inner: Arc<Inner>,
    total: Arc<AtomicU64>,
    services_cache_hits: Arc<AtomicU64>,
    services_cache_misses: Arc<AtomicU64>,
    tickets_cache_hits: Arc<AtomicU64>,
    tickets_cache_misses: Arc<AtomicU64>,
    resources_cache_hits: Arc<AtomicU64>,
    resources_cache_misses: Arc<AtomicU64>,
    auth_cache_hits: Arc<AtomicU64>,
    auth_cache_misses: Arc<AtomicU64>,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn record_cache_hit(&self) {
        self.services_cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_cache_miss(&self) {
        self.services_cache_misses.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_tickets_cache_hit(&self) {
        self.tickets_cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_tickets_cache_miss(&self) {
        self.tickets_cache_misses.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_resources_cache_hit(&self) {
        self.resources_cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_resources_cache_miss(&self) {
        self.resources_cache_misses.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_auth_cache_hit(&self) {
        self.auth_cache_hits.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_auth_cache_miss(&self) {
        self.auth_cache_misses.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record(&self, route: &str, status: u16, elapsed_ms: f64) {
        self.total.fetch_add(1, Ordering::Relaxed);
        let mut routes = self.inner.routes.lock().unwrap_or_else(|e| e.into_inner());
        let entry = routes.entry(route.to_string()).or_default();
        entry.count += 1;
        *entry.by_status.entry(status).or_insert(0) += 1;
        entry.total_ms += elapsed_ms;
        for (bucket, upper) in entry.buckets.iter_mut().zip(LATENCY_BUCKETS_MS) {
            if elapsed_ms <= upper {
                *bucket += 1;
            }
        }
    }

    /// 某归一化路由的快照：(请求数, 状态计数, 累计桶, 总耗时毫秒)。
    #[cfg(test)]
    pub(crate) fn route_snapshot(&self, route: &str) -> Option<RouteSnapshot> {
        let routes = self.inner.routes.lock().unwrap_or_else(|e| e.into_inner());
        routes
            .get(route)
            .map(|m| (m.count, m.by_status.clone(), m.buckets, m.total_ms))
    }

    /// Prometheus 文本格式渲染。
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str("# HELP http_requests_total Total HTTP requests by route, method and status (method in series name suffix encoded via label).\n");
        out.push_str("# TYPE http_requests_total counter\n");
        out.push_str("# HELP http_request_duration_ms HTTP request duration in milliseconds.\n");
        out.push_str("# TYPE http_request_duration_ms histogram\n");
        {
            let routes = self.inner.routes.lock().unwrap_or_else(|e| e.into_inner());
            let mut keys: Vec<&String> = routes.keys().collect();
            keys.sort();
            for key in keys {
                let m = &routes[key];
                let (route, method) = match key.split_once('\u{1f}') {
                    Some((r, m)) => (r, m),
                    None => (key.as_str(), ""),
                };
                for (status, count) in sorted_statuses(m) {
                    out.push_str(&format!(
                        "http_requests_total{{route=\"{route}\",method=\"{method}\",status=\"{status}\"}} {count}\n"
                    ));
                }
                for (idx, upper) in LATENCY_BUCKETS_MS.iter().enumerate() {
                    // 桶标签 `le` 用毫秒整数/原值，避免浮点格式化漂移。
                    let le = if upper.fract() == 0.0 {
                        format!("{}", *upper as u64)
                    } else {
                        upper.to_string()
                    };
                    out.push_str(&format!(
                        "http_request_duration_ms_bucket{{route=\"{route}\",method=\"{method}\",le=\"{le}\"}} {}\n",
                        m.buckets[idx]
                    ));
                }
                out.push_str(&format!(
                    "http_request_duration_ms_bucket{{route=\"{route}\",method=\"{method}\",le=\"+Inf\"}} {}\n",
                    m.count
                ));
                out.push_str(&format!(
                    "http_request_duration_ms_sum{{route=\"{route}\",method=\"{method}\"}} {}\n",
                    trim_num(m.total_ms)
                ));
                out.push_str(&format!(
                    "http_request_duration_ms_count{{route=\"{route}\",method=\"{method}\"}} {}\n",
                    m.count
                ));
            }
        }
        out.push_str("# HELP one_services_cache_hits_total Services list cache hits.\n");
        out.push_str("# TYPE one_services_cache_hits_total counter\n");
        out.push_str(&format!(
            "one_services_cache_hits_total {}\n",
            self.services_cache_hits.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_services_cache_misses_total Services list cache misses.\n");
        out.push_str("# TYPE one_services_cache_misses_total counter\n");
        out.push_str(&format!(
            "one_services_cache_misses_total {}\n",
            self.services_cache_misses.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_tickets_cache_hits_total Tickets list cache hits.\n");
        out.push_str("# TYPE one_tickets_cache_hits_total counter\n");
        out.push_str(&format!(
            "one_tickets_cache_hits_total {}\n",
            self.tickets_cache_hits.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_tickets_cache_misses_total Tickets list cache misses.\n");
        out.push_str("# TYPE one_tickets_cache_misses_total counter\n");
        out.push_str(&format!(
            "one_tickets_cache_misses_total {}\n",
            self.tickets_cache_misses.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_resources_cache_hits_total Resources list cache hits.\n");
        out.push_str("# TYPE one_resources_cache_hits_total counter\n");
        out.push_str(&format!(
            "one_resources_cache_hits_total {}\n",
            self.resources_cache_hits.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_resources_cache_misses_total Resources list cache misses.\n");
        out.push_str("# TYPE one_resources_cache_misses_total counter\n");
        out.push_str(&format!(
            "one_resources_cache_misses_total {}\n",
            self.resources_cache_misses.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_auth_cache_hits_total Auth token cache hits.\n");
        out.push_str("# TYPE one_auth_cache_hits_total counter\n");
        out.push_str(&format!(
            "one_auth_cache_hits_total {}\n",
            self.auth_cache_hits.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP one_auth_cache_misses_total Auth token cache misses.\n");
        out.push_str("# TYPE one_auth_cache_misses_total counter\n");
        out.push_str(&format!(
            "one_auth_cache_misses_total {}\n",
            self.auth_cache_misses.load(Ordering::Relaxed)
        ));
        out.push_str("# HELP http_server_requests_total Alias total (all routes).\n");
        out.push_str(&format!(
            "http_server_requests_total {}\n",
            self.total.load(Ordering::Relaxed)
        ));
        out
    }
}

/// 测试快照返回形状：请求数 / 状态计数 / 累计延迟桶 / 累计耗时毫秒。
#[cfg(test)]
pub(crate) type RouteSnapshot = (u64, HashMap<u16, u64>, [u64; 8], f64);

fn sorted_statuses(m: &RouteMetrics) -> Vec<(u16, u64)> {
    let mut v: Vec<(u16, u64)> = m.by_status.iter().map(|(k, c)| (*k, *c)).collect();
    v.sort_by_key(|(s, _)| *s);
    v
}

fn trim_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v:.3}")
    }
}

/// 入站请求 ID：只接受可见 ASCII 且长度在限内者，避免日志/头注入。
pub(crate) fn inbound_request_id(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(REQUEST_ID_HEADER)?.to_str().ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return None;
    }
    if !trimmed.bytes().all(|b| b.is_ascii_graphic() || b == b' ') {
        return None;
    }
    Some(trimmed.to_string())
}

pub(crate) async fn observability_middleware(
    axum::Extension(metrics): axum::Extension<MetricsRegistry>,
    mut request: Request,
    next: Next,
) -> Response {
    let request_id =
        inbound_request_id(request.headers()).unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let method = request.method().to_string();
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        request.headers_mut().insert(REQUEST_ID_HEADER, value);
    }
    // 写入 extensions 供后续处理器/日志取用（强类型，避免从已清洗头重解析）。
    let request_id_ext = RequestId(request_id.clone());
    request.extensions_mut().insert(request_id_ext.clone());
    let path = request.uri().path().to_string();
    let start = Instant::now();
    let span = tracing::info_span!("http_request", request_id = %request_id, method = %method);
    let response = async { next.run(request).await }.instrument(span).await;
    // 访问日志经 RequestId 扩展的 accessor 读取（同一值已注入 extensions，
    // 后续处理器经 Extension<RequestId> 取用同源），不回读已清洗请求头。
    let logged_request_id = request_id_ext.as_str().to_string();
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let status = response.status().as_u16();
    // MatchedPath 在中间件外层已注入但请求被消费后取不回，故用捕获路径归一化。
    // 日志 path 只记模板，绝不记 query 原文（防敏感参数泄露），也不记裸参数值。
    let route = normalize_path(&path);
    let key = format!("{route}\u{1f}{method}");
    metrics.record(&key, status, elapsed_ms);
    if StatusCode::from_u16(status)
        .map(|s| s.is_server_error())
        .unwrap_or(false)
    {
        tracing::error!(target: "http", request_id = %logged_request_id, method = %method, path = %route, status, latency_ms = elapsed_ms, "request completed");
    } else if StatusCode::from_u16(status)
        .map(|s| s.is_client_error())
        .unwrap_or(false)
    {
        tracing::warn!(target: "http", request_id = %logged_request_id, method = %method, path = %route, status, latency_ms = elapsed_ms, "request completed");
    } else {
        tracing::info!(target: "http", request_id = %logged_request_id, method = %method, path = %route, status, latency_ms = elapsed_ms, "request completed");
    }
    let mut response = response;
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        response.headers_mut().insert(REQUEST_ID_HEADER, value);
    }
    response
}

/// 无 `MatchedPath` 时的路径归一化：已知模板前缀折叠尾段参数。
/// 顺序敏感：先长后短。此函数不依赖 axum 扩展，保证中间件外层执行时可用。
pub(crate) fn normalize_path(path: &str) -> String {
    if path == METRICS_PATH {
        return "metrics".to_string();
    }
    for prefix in [
        "/api/services/",
        "/api/tickets/",
        "/api/resources/",
        "/api/users/",
    ] {
        if let Some(rest) = path.strip_prefix(prefix) {
            if !rest.is_empty() && !rest.contains('/') {
                return format!("{prefix}{{param}}");
            }
        }
    }
    match path {
        "/health"
        | "/ready"
        | "/api/workspace/sync"
        | "/api/services"
        | "/api/tickets"
        | "/api/resources"
        | "/api/auth/login"
        | "/api/auth/logout"
        | "/api/auth/me"
        | "/api/users" => path.to_string(),
        _ => "unmatched".to_string(),
    }
}

/// `GET /metrics` handler：与 `/health` 同级免鉴权。
pub(crate) async fn metrics_handler(State(state): State<crate::AppState>) -> impl IntoResponse {
    state.metrics.render()
}
