//! Axum `IntoResponse` implementation for [`AppError`].

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::errors::{AppError, FieldError};

#[derive(Serialize)]
struct ErrorEnvelope<'a> {
    error: ErrorBody<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    fields: &'a [FieldError],
}

impl AppError {
    fn status_and_code(&self) -> (StatusCode, &'static str, &str, &[FieldError]) {
        match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg, &[]),
            Self::Unauthenticated => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHENTICATED",
                "Authentication required",
                &[],
            ),
            Self::Forbidden(msg) => (StatusCode::FORBIDDEN, "FORBIDDEN", msg, &[]),
            Self::CsrfInvalid(msg) => (StatusCode::FORBIDDEN, "CSRF_INVALID", msg, &[]),
            Self::DeadlinePassed(msg) => (StatusCode::FORBIDDEN, "DEADLINE_PASSED", msg, &[]),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, "NOT_FOUND", msg, &[]),
            Self::Conflict(msg) => (StatusCode::CONFLICT, "CONFLICT", msg, &[]),
            Self::RevisionConflict(msg) => (StatusCode::CONFLICT, "REVISION_CONFLICT", msg, &[]),
            Self::PayloadTooLarge(msg) => {
                (StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE", msg, &[])
            }
            Self::ValidationFailed { message, fields } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_FAILED",
                message,
                fields,
            ),
            Self::PreconditionRequired(msg) => (
                StatusCode::PRECONDITION_REQUIRED,
                "PRECONDITION_REQUIRED",
                msg,
                &[],
            ),
            Self::RateLimited(msg) => (StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", msg, &[]),
            Self::ServiceUnavailable(msg) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
                msg,
                &[],
            ),
            Self::Database(_) | Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                "An unexpected error occurred",
                &[],
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message, fields) = self.status_and_code();
        let envelope = ErrorEnvelope {
            error: ErrorBody {
                code,
                message,
                fields,
            },
        };
        (status, Json(envelope)).into_response()
    }
}
