use crate::handlers::{json_rejection, query_rejection, run_blocking, run_blocking_read};
use crate::{ApiError, AppState};
use axum::{
    extract::{
        connect_info::ConnectInfo,
        rejection::{JsonRejection, QueryRejection},
        Extension, Path, Query, Request, State,
    },
    http::{header, HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use core_engine::{
    hash_password, password_hash_needs_rehash, verify_password, DUMMY_PASSWORD_HASH,
};
use serde::Deserialize;
use shared_types::{CreateUserRequest, LoginRequest, Page, User};
use std::net::{IpAddr, SocketAddr};

// ---- 认证中间件 ----

/// 中间件已认证的请求只携带一次认证结果，避免 me/logout 重复查 token。
#[derive(Clone)]
pub(crate) struct AuthenticatedToken(pub(crate) String);

fn now_iso8601() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    let millis = duration.subsec_millis();
    // 与 core-engine/storage 使用的 `YYYY-MM-DDTHH:MM:SS.mmmZ` 格式对齐（字典序可比较）。
    // 用当前毫秒值；仅用于缓存过期快速判断，DB 仍是最终事实源。
    let days = secs / 86_400;
    let time_of_day = secs % 86_400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;
    let seconds = time_of_day % 60;
    // civil_from_days (algorithm from Howard Hinnant, public domain)
    let z = days as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}T{hours:02}:{minutes:02}:{seconds:02}.{millis:03}Z")
}

pub(crate) async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    // `enabled == false` 时全部放行。
    if !state.auth.enabled {
        return next.run(request).await;
    }

    let method = request.method().clone();
    let path = request.uri().path().to_string();

    // 免鉴权：`/health`、`GET /ready`、`GET /metrics`、`POST /api/auth/login`。
    if method == Method::GET && path == "/health" {
        return next.run(request).await;
    }
    if method == Method::GET && path == "/ready" {
        return next.run(request).await;
    }
    if method == Method::GET && path == "/metrics" {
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

    let now = now_iso8601();
    let user = if let Some(cached) = state.auth_cache.get(&token, &now) {
        state.metrics.record_auth_cache_hit();
        cached
    } else {
        state.metrics.record_auth_cache_miss();
        let auth_token = token.clone();
        match run_blocking_read(state.clone(), move |engine| {
            engine.authenticate_with_expiry_readonly(&auth_token)
        })
        .await
        {
            Ok((user, expires_at)) => {
                state
                    .auth_cache
                    .insert(token.clone(), user.clone(), expires_at);
                user
            }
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

    // 复用本次认证结果给 handler（me 直接取 user，logout 直接吊销该 token）。
    request.extensions_mut().insert(user);
    request.extensions_mut().insert(AuthenticatedToken(token));
    next.run(request).await
}

/// 从 `Authorization: Bearer <token>` 头提取 token。
pub(crate) fn bearer_token(request: &Request) -> Option<String> {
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

pub(crate) fn is_write_method(method: &Method) -> bool {
    matches!(*method, Method::POST | Method::PATCH | Method::DELETE)
}

pub(crate) fn is_users_path(path: &str) -> bool {
    path == "/api/users" || path.starts_with("/api/users/")
}

pub(crate) fn is_auth_logout_path(method: &Method, path: &str) -> bool {
    *method == Method::POST && path == "/api/auth/logout"
}

// ---- 认证 / 用户管理 handlers ----

/// 登录来源 IP：只信任来自显式可信代理的转发头。
///
/// - 无 `ConnectInfo`（例如测试直调：未走真实 TCP 服务）时不采信任何转发头，
///   返回 `"unknown"`，限流退化为纯用户名维度；
/// - 直连对端 IP 不在 `trusted_proxies` 中时忽略 `X-Forwarded-For` /
///   `X-Real-IP`，直接使用对端 IP（伪造转发头无法绕过限流或嫁祸他人）；
/// - 仅在直连对端属于可信代理时，按 `X-Forwarded-For` 首跳、`X-Real-IP`
///   顺序取一个合法 IP，均不可用时回退到代理自身 IP。
pub(crate) fn login_client_ip(
    headers: &HeaderMap,
    connect: Option<&ConnectInfo<SocketAddr>>,
    trusted_proxies: &[IpAddr],
) -> String {
    let Some(ConnectInfo(addr)) = connect else {
        return "unknown".to_string();
    };
    let peer = addr.ip();
    if !trusted_proxies.contains(&peer) {
        return peer.to_string();
    }
    for name in ["x-forwarded-for", "x-real-ip"] {
        if let Some(value) = headers.get(name).and_then(|v| v.to_str().ok()) {
            let first = value.split(',').next().unwrap_or_default().trim();
            if let Ok(ip) = first.parse::<IpAddr>() {
                return ip.to_string();
            }
        }
    }
    peer.to_string()
}

pub(crate) async fn login(
    State(state): State<AppState>,
    connect: Option<Extension<ConnectInfo<SocketAddr>>>,
    headers: HeaderMap,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<shared_types::LoginResponse>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    // 限流维度：来源 IP + 用户名（trim 后小写，与 DB 的 NOCASE 查询一致）。
    let key = format!(
        "{}\0{}",
        login_client_ip(
            &headers,
            connect.as_ref().map(|Extension(c)| c),
            &state.auth.trusted_proxies
        ),
        request.username.trim().to_lowercase()
    );
    // 限流判定在 PBKDF2 之前：被拒绝的请求不再消耗哈希 CPU。
    if !state.login_limiter.is_allowed(&key) {
        return Err(ApiError::rate_limited());
    }
    // 阶段一（短锁）：仅取 user+password_hash 副本，随即释放引擎锁。
    let username = request.username.clone();
    let found = run_blocking(state.clone(), move |engine| {
        engine.get_user_by_username(&username)
    })
    .await?;
    // 阶段二（锁外，blocking 线程池）：慢速 PBKDF2。用户不存在走 dummy
    // 匀时同样锁外；错误语义与 engine.login 一致（统一 Unauthorized）。
    let (user, password_hash) = match found {
        Some((user, hash)) => (Some(user), hash),
        None => (None, DUMMY_PASSWORD_HASH.to_string()),
    };
    let needs_rehash = password_hash_needs_rehash(&password_hash);
    let password = request.password.clone();
    let password_for_rehash = request.password;
    let hash_for_verify = password_hash.clone();
    let verified =
        tokio::task::spawn_blocking(move || verify_password(&password, &hash_for_verify))
            .await
            .map_err(|error| ApiError::Task(error.to_string()))?;
    if user.is_none() || !verified {
        state.login_limiter.record_failure(&key);
        return Err(ApiError::unauthorized("invalid username or password"));
    }
    let user = user.unwrap_or_else(|| unreachable!("verified implies user present"));
    // 旧低迭代哈希在成功登录后按当前参数升级；重算在锁外进行，落库仅短锁。
    if needs_rehash {
        let new_hash = tokio::task::spawn_blocking(move || hash_password(&password_for_rehash))
            .await
            .map_err(|error| ApiError::Task(error.to_string()))?;
        let user_id = user.id.clone();
        match run_blocking(state.clone(), move |engine| {
            engine.update_password_hash(&user_id, &new_hash)
        })
        .await
        {
            Ok(true) => {}
            Ok(false) => tracing::warn!("user disappeared before password hash upgrade"),
            Err(error) => tracing::warn!(%error, "failed to upgrade password hash after login"),
        }
    }
    // 阶段三（短锁）：仅签发 token。
    let response =
        run_blocking(state.clone(), move |engine| engine.issue_login_token(&user)).await?;
    state.login_limiter.record_success(&key);
    Ok(Json(response))
}

pub(crate) async fn logout(
    State(state): State<AppState>,
    authenticated: Option<Extension<AuthenticatedToken>>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    // auth 开启时直接复用中间件已解析并认证的 token，不再重复解析请求头；
    // auth 关闭时中间件放行，仍按原语义尝试吊销请求携带的 token。
    let token = match authenticated {
        Some(Extension(AuthenticatedToken(token))) => Some(token),
        None => bearer_token_header(&headers),
    };
    if let Some(token) = token {
        state.auth_cache.remove(&token);
        run_blocking(state, move |engine| engine.logout(&token)).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn me(
    State(state): State<AppState>,
    authenticated: Option<Extension<User>>,
    headers: HeaderMap,
) -> Result<Json<User>, ApiError> {
    // auth 开启时中间件已认证并注入 User，直接返回，避免重复查库。
    if let Some(Extension(user)) = authenticated {
        return Ok(Json(user));
    }
    // auth 关闭时中间件放行：保留对显式 token 的解析（有效则返回用户）。
    if !state.auth.enabled {
        if let Some(token) = bearer_token_header(&headers) {
            if let Ok((user, _)) = run_blocking_read(state.clone(), move |engine| {
                engine.authenticate_with_expiry_readonly(&token)
            })
            .await
            {
                return Ok(Json(user));
            }
        }
        return Ok(Json(anonymous_user()));
    }
    Err(ApiError::unauthorized("missing or invalid bearer token"))
}

/// 鉴权关闭时返回的占位匿名用户。
pub(crate) fn anonymous_user() -> User {
    User {
        id: String::new(),
        username: String::new(),
        role: shared_types::Role::default(),
        created_at: String::new(),
    }
}

pub(crate) async fn list_users(
    State(state): State<AppState>,
    query: Result<Query<UserParams>, QueryRejection>,
) -> Result<Json<Page<User>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let page = run_blocking_read(state, move |engine| {
        engine.list_users(params.limit, params.offset)
    })
    .await?;
    Ok(Json(page))
}

pub(crate) async fn create_user(
    State(state): State<AppState>,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    // 校验/重名检查走短锁；PBKDF2 在锁外 spawn_blocking，避免持全局引擎锁阻塞其他请求。
    let validation_request = request.clone();
    run_blocking(state.clone(), move |engine| {
        engine.validate_create_user(&validation_request)
    })
    .await?;
    let password = request.password.clone();
    let password_hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|error| ApiError::Task(error.to_string()))?;
    let user = run_blocking(state, move |engine| {
        engine.create_user_with_password_hash(&request, &password_hash)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub(crate) async fn delete_user(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let uid = user_id.clone();
    run_blocking(state.clone(), move |engine| engine.delete_user(&user_id)).await?;
    state.auth_cache.remove_user(&uid);
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct UserParams {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

pub(crate) fn bearer_token_header(headers: &HeaderMap) -> Option<String> {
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
