//! Normalizes and validates optional `http://` / `https://` URL fields into `AppResult<Option<String>>`.

use crate::errors::{AppError, AppResult, FieldError};
use crate::utils::validation::validate_http_url;

/// Trims an optional URL input, mapping `None` or blank strings to `Ok(None)`,
/// and returning `422 VALIDATION_FAILED` scoped to `field` when invalid.
pub fn normalize_optional_http_url(raw: Option<String>, field: &str) -> AppResult<Option<String>> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    validate_http_url(trimmed)
        .map(Some)
        .map_err(|msg| AppError::ValidationFailed {
            message: "Invalid URL".to_string(),
            fields: vec![FieldError {
                path: field.to_string(),
                code: "url".to_string(),
                message: msg.to_string(),
            }],
        })
}
