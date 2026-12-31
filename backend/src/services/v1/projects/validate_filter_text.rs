//! Shared NUL-byte validation helper for optional project filter strings.

use crate::errors::{AppError, AppResult, FieldError};

/// Rejects NUL bytes in optional `q` and `chain` query parameters.
pub fn reject_nul_in_project_filters(q: Option<&str>, chain: Option<&str>) -> AppResult<()> {
    let mut fields = Vec::new();
    if q.is_some_and(|v| v.contains('\0')) {
        fields.push(FieldError {
            path: "q".to_string(),
            code: "invalid_char".to_string(),
            message: "Must not contain NUL bytes".to_string(),
        });
    }
    if chain.is_some_and(|v| v.contains('\0')) {
        fields.push(FieldError {
            path: "chain".to_string(),
            code: "invalid_char".to_string(),
            message: "Must not contain NUL bytes".to_string(),
        });
    }
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid filter parameters".to_string(),
            fields,
        });
    }
    Ok(())
}
