//! Shared validation helper for audited operator `reason` strings.

use crate::errors::{AppError, AppResult, FieldError};

const MAX_REASON_CHARS: usize = 500;

/// Trims `raw` and enforces non-empty length `<= 500` characters without NUL bytes.
pub fn validate_reason(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') || trimmed.chars().count() > MAX_REASON_CHARS {
        return Err(AppError::ValidationFailed {
            message: "Reason is required".to_string(),
            fields: vec![FieldError {
                path: "reason".to_string(),
                code: "invalid".to_string(),
                message: "Must be between 1 and 500 characters without NUL bytes".to_string(),
            }],
        });
    }

    Ok(trimmed.to_string())
}
