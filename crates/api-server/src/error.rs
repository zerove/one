use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use core_engine::EngineError;
use serde::Serialize;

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
    pub(crate) fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::Client {
            status: StatusCode::BAD_REQUEST,
            code,
            message: message.into(),
        }
    }

    pub(crate) fn invalid_ticket_status(status: &str) -> Self {
        Self::bad_request(
            "invalid_ticket_status",
            format!(
                "invalid ticket status: {status}; expected open, in_progress, resolved, closed"
            ),
        )
    }

    pub(crate) fn route_not_found() -> Self {
        Self::Client {
            status: StatusCode::NOT_FOUND,
            code: "not_found",
            message: "route not found".into(),
        }
    }

    pub(crate) fn method_not_allowed() -> Self {
        Self::Client {
            status: StatusCode::METHOD_NOT_ALLOWED,
            code: "method_not_allowed",
            message: "method not allowed".into(),
        }
    }

    pub(crate) fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized(message.into())
    }

    pub(crate) fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub(crate) fn rate_limited() -> Self {
        Self::Client {
            status: StatusCode::TOO_MANY_REQUESTS,
            code: "too_many_requests",
            message: "too many failed login attempts; try again later".into(),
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
