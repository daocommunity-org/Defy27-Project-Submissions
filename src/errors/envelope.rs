//! Shared JSON error envelope types serialized by `AppError` and `format_error_response`.

use serde::Serialize;

use crate::errors::FieldError;

/// Top-level JSON wrapper emitted by all API error responses (`{"error":{...}}`).
#[derive(Serialize)]
pub struct ErrorEnvelope<'a> {
    /// Structured error details.
    pub error: ErrorBody<'a>,
}

/// Inner error object inside [`ErrorEnvelope`].
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorBody<'a> {
    /// Stable machine-readable error code.
    pub code: &'a str,
    /// Human-readable message (generic safe string in `production`, diagnostic in `development`).
    pub message: &'a str,
    /// Per-field validation failures (omitted when empty).
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub fields: &'a [FieldError],
    /// Server-generated or validated correlation ID (omitted when not yet attached).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<&'a str>,
}
