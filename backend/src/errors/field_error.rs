//! Field-level validation error struct.

use serde::Serialize;

/// Field-level validation error included in `422 VALIDATION_FAILED` responses.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    /// Field path reported by `validator` (e.g. `"display_name"`, `"profile.email"`, or `"__all__"`).
    pub path: String,
    /// Machine-readable validation rule code (e.g. `"length"`, `"email"`).
    pub code: String,
    /// Human-readable validation message.
    pub message: String,
}
