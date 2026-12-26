//! Axum `IntoResponse` implementation for [`AppError`].
//!
//! Fails closed by always serializing generic production-safe messages and attaching
//! [`DevErrorContext`] to response extensions so `format_error_response` middleware
//! can substitute detailed diagnostic messages only when `APP_ENV=development`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::errors::{AppError, DevErrorContext, FieldError};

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
    fn into_context(self) -> DevErrorContext {
        match self {
            Self::BadRequest(msg) => DevErrorContext {
                status: StatusCode::BAD_REQUEST,
                code: "BAD_REQUEST",
                safe_message: "Invalid request payload",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::Unauthenticated => DevErrorContext {
                status: StatusCode::UNAUTHORIZED,
                code: "UNAUTHENTICATED",
                safe_message: "Authentication required",
                dev_message: "Authentication required".to_string(),
                fields: Vec::new(),
            },
            Self::Forbidden(msg) => DevErrorContext {
                status: StatusCode::FORBIDDEN,
                code: "FORBIDDEN",
                safe_message: "Access denied",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::CsrfInvalid(msg) => DevErrorContext {
                status: StatusCode::FORBIDDEN,
                code: "CSRF_INVALID",
                safe_message: "Request blocked by security policy",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::DeadlinePassed(msg) => DevErrorContext {
                status: StatusCode::FORBIDDEN,
                code: "DEADLINE_PASSED",
                safe_message: "Submission window is closed",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::NotFound(msg) => DevErrorContext {
                status: StatusCode::NOT_FOUND,
                code: "NOT_FOUND",
                safe_message: "Resource not found",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::Conflict(msg) => DevErrorContext {
                status: StatusCode::CONFLICT,
                code: "CONFLICT",
                safe_message: "Resource conflict",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::RevisionConflict(msg) => DevErrorContext {
                status: StatusCode::CONFLICT,
                code: "REVISION_CONFLICT",
                safe_message: "Resource has been modified; refresh and retry",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::PayloadTooLarge(msg) => DevErrorContext {
                status: StatusCode::PAYLOAD_TOO_LARGE,
                code: "PAYLOAD_TOO_LARGE",
                safe_message: "Request payload exceeds maximum allowed size",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::ValidationFailed { message, fields } => DevErrorContext {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "VALIDATION_FAILED",
                safe_message: "Request validation failed",
                dev_message: message,
                fields,
            },
            Self::PreconditionRequired(msg) => DevErrorContext {
                status: StatusCode::PRECONDITION_REQUIRED,
                code: "PRECONDITION_REQUIRED",
                safe_message: "Missing required precondition header",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::RateLimited(msg) => DevErrorContext {
                status: StatusCode::TOO_MANY_REQUESTS,
                code: "RATE_LIMITED",
                safe_message: "Too many requests; please try again later",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::ServiceUnavailable(msg) => DevErrorContext {
                status: StatusCode::SERVICE_UNAVAILABLE,
                code: "SERVICE_UNAVAILABLE",
                safe_message: "Service temporarily unavailable",
                dev_message: msg,
                fields: Vec::new(),
            },
            Self::Database(err) => DevErrorContext {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                code: "INTERNAL_ERROR",
                safe_message: "An unexpected error occurred",
                dev_message: format!("database error: {err}"),
                fields: Vec::new(),
            },
            Self::Internal(msg) => DevErrorContext {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                code: "INTERNAL_ERROR",
                safe_message: "An unexpected error occurred",
                dev_message: format!("internal error: {msg}"),
                fields: Vec::new(),
            },
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let ctx = self.into_context();
        let envelope = ErrorEnvelope {
            error: ErrorBody {
                code: ctx.code,
                message: ctx.safe_message,
                fields: &ctx.fields,
            },
        };
        let mut response = (ctx.status, Json(envelope)).into_response();
        response.extensions_mut().insert(ctx);
        response
    }
}
