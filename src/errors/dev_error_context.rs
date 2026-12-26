//! Extension payload carrying safe and development error messages for response formatting.

use axum::http::StatusCode;

use crate::errors::FieldError;

/// Attached to error responses by `AppError::into_response()` so `format_error_response`
/// middleware can emit generic messages in production and clear diagnostic messages in development.
#[derive(Clone, Debug)]
pub struct DevErrorContext {
    /// HTTP status code of the error response.
    pub status: StatusCode,
    /// Stable machine-readable error code.
    pub code: &'static str,
    /// Safe, generic message suitable for production responses.
    pub safe_message: &'static str,
    /// Detailed diagnostic message emitted only in `APP_ENV=development`.
    pub dev_message: String,
    /// Structured validation field errors (included in both modes when non-empty).
    pub fields: Vec<FieldError>,
}
