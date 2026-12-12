//! Field-level validation error struct.

use serde::Serialize;

/// Field-level validation error included in `422 VALIDATION_FAILED` responses.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    /// Dot-separated JSON field path (e.g. `"displayName"`).
    pub path: String,
    /// Machine-readable validation rule code (e.g. `"length"`, `"email"`).
    pub code: String,
    /// Human-readable validation message.
    pub message: String,
}
