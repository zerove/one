use crate::{ApiError, AppState};
use axum::{
    extract::{
        rejection::{JsonRejection, QueryRejection},
        Path, Query, State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode},
    Json,
};
use core_engine::{CoreEngine, EngineError};
use percent_encoding::{utf8_percent_encode, CONTROLS};
use serde::{Deserialize, Serialize};
use shared_types::{
    CreateTicketRequest, GenericResource, Page, ServiceItem, ServiceTicket, TicketStatus,
    UpdateTicketStatusRequest, UpsertResourceRequest,
};
use std::str::FromStr;

const LOCATION_SEGMENT: &percent_encoding::AsciiSet = &CONTROLS
    .add(b'/')
    .add(b' ')
    .add(b'"')
    .add(b'<')
    .add(b'>')
    .add(b'`')
    .add(b'?')
    .add(b'#');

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

#[derive(Serialize)]
pub(crate) struct HealthResponse {
    status: &'static str,
}

pub(crate) async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

/// 就绪探针：执行一次轻量存储读探活。成功 200 `{"status":"ok"}`；
/// 存储读失败返回 503 与现有错误信封 `{"error":{"code","message"}}` 一致
/// （code=`not_ready`）。不记录任何请求头/体；错误经 `tracing::error!` 留痕。
pub(crate) async fn readiness(
    State(state): State<AppState>,
) -> Result<Json<HealthResponse>, ApiError> {
    // get_services(limit=1) 是一次真实只读查询：表缺失/IO/锁异常在此暴露，
    // 比 SELECT 1 更贴近实际读路径，且零新增 core-engine 接口。
    if let Err(error) = run_blocking_read(state, |engine| {
        engine.get_services(None, Some(1), Some(0)).map(|_| ())
    })
    .await
    {
        tracing::error!(error = %error, "readiness check failed");
        return Err(ApiError::Client {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: "not_ready",
            message: "storage not ready".into(),
        });
    }
    Ok(Json(HealthResponse { status: "ok" }))
}

pub(crate) async fn route_not_found() -> ApiError {
    ApiError::route_not_found()
}

pub(crate) async fn method_not_allowed() -> ApiError {
    ApiError::method_not_allowed()
}

#[derive(Debug, Deserialize)]
pub struct SyncCountRequest {
    pub instances: u32,
}

pub(crate) async fn sync_count(
    State(state): State<AppState>,
    payload: Result<Json<SyncCountRequest>, JsonRejection>,
) -> Result<Json<u32>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let instances = request.instances;
    let synced = run_blocking(state, move |engine| engine.sync_count(instances)).await?;
    Ok(Json(synced))
}

pub(crate) async fn list_services(
    State(state): State<AppState>,
    query: Result<Query<ServiceParams>, QueryRejection>,
) -> Result<Json<Page<ServiceItem>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let cache_key = format!(
        "cat={}|limit={}|offset={}",
        params.category.as_deref().unwrap_or(""),
        params.limit.unwrap_or(0),
        params.offset.unwrap_or(0)
    );
    if let Some(page) = state
        .services_list_cache
        .get(&cache_key, state.list_cache_ttl)
    {
        state.metrics.record_cache_hit();
        return Ok(Json(page));
    }
    state.metrics.record_cache_miss();
    let key = cache_key.clone();
    let page = run_blocking_read(state.clone(), move |engine| {
        engine.get_services(params.category.as_deref(), params.limit, params.offset)
    })
    .await?;
    state.services_list_cache.insert(
        key,
        page.clone(),
        state.list_cache_capacity,
        state.list_cache_ttl,
    );
    Ok(Json(page))
}

pub(crate) async fn register_service(
    State(state): State<AppState>,
    payload: Result<Json<ServiceItem>, JsonRejection>,
) -> Result<(StatusCode, HeaderMap, Json<ServiceItem>), ApiError> {
    let Json(item) = payload.map_err(json_rejection)?;
    let item_to_store = item.clone();
    let created = run_blocking(state.clone(), move |engine| {
        engine.register_service(&item_to_store)
    })
    .await?;
    state.services_list_cache.clear();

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

pub(crate) async fn get_service(
    State(state): State<AppState>,
    Path(service_id): Path<String>,
) -> Result<Json<ServiceItem>, ApiError> {
    let item = run_blocking_read(state, move |engine| engine.get_service(&service_id)).await?;
    Ok(Json(item))
}

pub(crate) async fn create_ticket(
    State(state): State<AppState>,
    payload: Result<Json<CreateTicketRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ServiceTicket>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let ticket = run_blocking(state.clone(), move |engine| engine.create_ticket(&request)).await?;
    state.tickets_list_cache.clear();
    Ok((StatusCode::CREATED, Json(ticket)))
}

pub(crate) async fn get_ticket(
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
) -> Result<Json<ServiceTicket>, ApiError> {
    let ticket = run_blocking_read(state, move |engine| engine.get_ticket(&ticket_id)).await?;
    Ok(Json(ticket))
}

pub(crate) async fn list_tickets(
    State(state): State<AppState>,
    query: Result<Query<TicketParams>, QueryRejection>,
) -> Result<Json<Page<ServiceTicket>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let status = parse_ticket_status(params.status.as_deref())?;
    let cache_key = format!(
        "svc={}|status={}|limit={}|offset={}",
        params.service_id.as_deref().unwrap_or(""),
        params.status.as_deref().unwrap_or(""),
        params.limit.unwrap_or(0),
        params.offset.unwrap_or(0)
    );
    if let Some(page) = state
        .tickets_list_cache
        .get(&cache_key, state.list_cache_ttl)
    {
        state.metrics.record_tickets_cache_hit();
        return Ok(Json(page));
    }
    state.metrics.record_tickets_cache_miss();
    let key = cache_key.clone();
    let page = run_blocking_read(state.clone(), move |engine| {
        engine.list_tickets(
            params.service_id.as_deref(),
            status,
            params.limit,
            params.offset,
        )
    })
    .await?;
    state.tickets_list_cache.insert(
        key,
        page.clone(),
        state.list_cache_capacity,
        state.list_cache_ttl,
    );
    Ok(Json(page))
}

pub(crate) async fn update_ticket(
    State(state): State<AppState>,
    Path(ticket_id): Path<String>,
    payload: Result<Json<UpdateTicketStatusRequest>, JsonRejection>,
) -> Result<Json<ServiceTicket>, ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let ticket = run_blocking(state.clone(), move |engine| {
        engine.update_ticket_status(&ticket_id, request.status)
    })
    .await?;
    state.tickets_list_cache.clear();
    Ok(Json(ticket))
}

pub(crate) async fn list_resources(
    State(state): State<AppState>,
    query: Result<Query<ResourceParams>, QueryRejection>,
) -> Result<Json<Page<GenericResource>>, ApiError> {
    let Query(params) = query.map_err(query_rejection)?;
    let cache_key = format!(
        "kind={}|limit={}|offset={}",
        params.kind.as_deref().unwrap_or(""),
        params.limit.unwrap_or(0),
        params.offset.unwrap_or(0)
    );
    if let Some(page) = state
        .resources_list_cache
        .get(&cache_key, state.list_cache_ttl)
    {
        state.metrics.record_resources_cache_hit();
        return Ok(Json(page));
    }
    state.metrics.record_resources_cache_miss();
    let key = cache_key.clone();
    let page = run_blocking_read(state.clone(), move |engine| {
        engine.list_resources(params.kind.as_deref(), params.limit, params.offset)
    })
    .await?;
    state.resources_list_cache.insert(
        key,
        page.clone(),
        state.list_cache_capacity,
        state.list_cache_ttl,
    );
    Ok(Json(page))
}

pub(crate) async fn upsert_resource(
    State(state): State<AppState>,
    payload: Result<Json<UpsertResourceRequest>, JsonRejection>,
) -> Result<(StatusCode, HeaderMap, Json<GenericResource>), ApiError> {
    let Json(request) = payload.map_err(json_rejection)?;
    let request_to_store = request.clone();
    let resource = run_blocking(state.clone(), move |engine| {
        engine.upsert_resource(&request_to_store)
    })
    .await?;
    state.resources_list_cache.clear();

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

pub(crate) async fn get_resource(
    State(state): State<AppState>,
    Path(resource_id): Path<String>,
) -> Result<Json<GenericResource>, ApiError> {
    let resource =
        run_blocking_read(state, move |engine| engine.get_resource(&resource_id)).await?;
    Ok(Json(resource))
}

pub(crate) async fn delete_resource(
    State(state): State<AppState>,
    Path(resource_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    run_blocking(state.clone(), move |engine| {
        engine.delete_resource(&resource_id)
    })
    .await?;
    state.resources_list_cache.clear();
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) fn parse_ticket_status(value: Option<&str>) -> Result<Option<TicketStatus>, ApiError> {
    value
        .map(|raw| TicketStatus::from_str(raw).map_err(|_| ApiError::invalid_ticket_status(raw)))
        .transpose()
}
pub(crate) fn query_rejection(rejection: QueryRejection) -> ApiError {
    ApiError::bad_request("invalid_query", rejection.body_text())
}

pub(crate) fn json_rejection(rejection: JsonRejection) -> ApiError {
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

pub(crate) async fn run_blocking<T, F>(state: AppState, operation: F) -> Result<T, ApiError>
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

pub(crate) async fn run_blocking_read<T, F>(state: AppState, operation: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce(&CoreEngine) -> Result<T, EngineError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let idx = state
            .read_rr
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let engine = &state.read_engines[idx % state.read_engines.len()];
        let engine = engine
            .lock()
            .map_err(|_| ApiError::Task("engine mutex poisoned".into()))?;
        operation(&engine).map_err(ApiError::from)
    })
    .await
    .map_err(|error| ApiError::Task(error.to_string()))?
}
