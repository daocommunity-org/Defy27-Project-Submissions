//! Shared validation helper for pagination query bounds (`page >= 1`, `1 <= limit <= 100`).

use crate::errors::{AppError, AppResult, FieldError};

/// Validates pagination parameters, returning `422 VALIDATION_FAILED` when out of bounds.
pub fn validate_pagination(page: u64, limit: u64) -> AppResult<()> {
    let mut fields = Vec::new();
    if page < 1 {
        fields.push(FieldError {
            path: "page".to_string(),
            code: "range".to_string(),
            message: "Must be at least 1".to_string(),
        });
    }
    if !(1..=100).contains(&limit) {
        fields.push(FieldError {
            path: "limit".to_string(),
            code: "range".to_string(),
            message: "Must be between 1 and 100".to_string(),
        });
    }
    if page >= 1 && (1..=100).contains(&limit) {
        let offset_ok = page
            .checked_sub(1)
            .and_then(|p| p.checked_mul(limit))
            .is_some_and(|offset| i64::try_from(offset).is_ok());
        if !offset_ok {
            fields.push(FieldError {
                path: "page".to_string(),
                code: "range".to_string(),
                message: "Page offset is out of range".to_string(),
            });
        }
    }
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid pagination parameters".to_string(),
            fields,
        });
    }
    Ok(())
}
