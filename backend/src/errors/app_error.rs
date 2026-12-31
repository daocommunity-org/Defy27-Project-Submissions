//! Unified domain/HTTP error enum (`AppError`) and `AppResult` alias.

use crate::errors::FieldError;

/// Convenience result alias using [`AppError`].
pub type AppResult<T> = Result<T, AppError>;

/// Unified domain and HTTP error type for all API endpoints.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// `400 Bad Request` — malformed JSON, unknown fields, or invalid query/headers.
    #[error("{0}")]
    BadRequest(String),

    /// `401 Unauthorized` — missing, expired, or revoked session.
    #[error("Authentication required")]
    Unauthenticated,

    /// `403 Forbidden` — authenticated user lacks required role or resource scope.
    #[error("{0}")]
    Forbidden(String),

    /// `403 Forbidden` (`CSRF_INVALID`) — missing/invalid `X-CSRF-Token` or `Origin`.
    #[error("{0}")]
    CsrfInvalid(String),

    /// `403 Forbidden` (`DEADLINE_PASSED`) — action attempted outside the event window.
    #[error("{0}")]
    DeadlinePassed(String),

    /// `404 Not Found` — resource missing or concealed.
    #[error("{0}")]
    NotFound(String),

    /// `409 Conflict` — duplicate entry or conflicting state.
    #[error("{0}")]
    Conflict(String),

    /// `409 Conflict` (`REVISION_CONFLICT`) — stale `If-Match` revision.
    #[error("{0}")]
    RevisionConflict(String),

    /// `413 Payload Too Large` — request body or upload exceeds limit.
    #[error("{0}")]
    PayloadTooLarge(String),

    /// `422 Unprocessable Entity` — payload failed schema/semantic validation.
    #[error("{message}")]
    ValidationFailed {
        /// Summary message.
        message: String,
        /// Per-field validation failures.
        fields: Vec<FieldError>,
    },

    /// `428 Precondition Required` — missing `If-Match` header.
    #[error("{0}")]
    PreconditionRequired(String),

    /// `429 Too Many Requests` — rate limit exceeded.
    #[error("{0}")]
    RateLimited(String),

    /// `503 Service Unavailable` — transient database/dependency failure.
    #[error("{0}")]
    ServiceUnavailable(String),

    /// `500 Internal Server Error` — database error (details never exposed to client).
    #[error("database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    /// `500 Internal Server Error` — unexpected internal error (details never exposed to client).
    #[error("internal error: {0}")]
    Internal(String),
}
