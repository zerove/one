use axum::{
    extract::{
        rejection::{JsonRejection, QueryRejection},
        Path, Query, State,
    },
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use core_engine::{CoreEngine, EngineError};
use percent_encoding::{utf8_percent_encode, CONTROLS};
use serde::{Deserialize, Serialize};
use shared_types::{
    CreateTicketRequest, GenericResource, Page, ServiceItem, ServiceTicket, TicketStatus,
    UpdateTicketStatusRequest, UpsertResourceRequest,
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

#[derive(Clone)]
pub struct AppState {
    engine: Arc<Mutex<CoreEngine>>,
}

impl AppState {
    pub fn new(engine: CoreEngine) -> Self {
        Self {
            engine: Arc::new(Mutex::new(engine)),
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
        .route("/api/services", get(list_services).post(register_service))
        .route("/api/services/{service_id}", get(get_service))
        .route("/api/tickets", get(list_tickets).post(create_ticket))
        .route(
            "/api/tickets/{ticket_id}",
            get(get_ticket).patch(update_ticket),
        )
        .route(
            "/api/resources",
            get(list_resources).post(upsert_resource),
        )
        .route(
            "/api/resources/{resource_id}",
            get(get_resource).delete(delete_resource),
        )
        .fallback(route_not_found)
        .method_not_allowed_fallback(method_not_allowed)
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
    let resource =
        run_blocking(state, move |engine| engine.upsert_resource(&request_to_store)).await?;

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

fn cors_layer() -> CorsLayer {
    let configured = std::env::var("CORS_ORIGINS").unwrap_or_else(|_| DEFAULT_CORS_ORIGINS.into());
    let origins: Vec<HeaderValue> = configured
        .split(',')
        .filter_map(|origin| origin.trim().parse().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE])
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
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
        create_router(AppState::new(CoreEngine::new(":memory:").unwrap()))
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
}
