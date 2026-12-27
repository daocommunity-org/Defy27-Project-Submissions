//! Validates nullable `PATCH` URL fields (`omitted` vs `null` vs `"url"`), collecting field errors.

use crate::errors::{AppError, AppResult, FieldError};
use crate::utils::validation::normalize_optional_http_url;

/// Validates a tri-state `Option<Option<String>>` URL field for `PATCH` requests:
/// - `None` (omitted) -> `Ok(None)`
/// - `Some(None)` (`null`) -> `Ok(Some(None))`
/// - `Some(Some(raw))` -> normalizes via [`normalize_optional_http_url`], appending validation
///   errors to `fields` (returning `Ok(None)`) and propagating any unexpected error.
pub fn validate_nullable_http_url(
    raw: Option<Option<String>>,
    field: &str,
    fields: &mut Vec<FieldError>,
) -> AppResult<Option<Option<String>>> {
    match raw {
        None => Ok(None),
        Some(None) => Ok(Some(None)),
        Some(Some(val)) => match normalize_optional_http_url(Some(val), field) {
            Ok(normalized) => Ok(Some(normalized)),
            Err(AppError::ValidationFailed {
                fields: err_fields, ..
            }) => {
                fields.extend(err_fields);
                Ok(None)
            }
            Err(err) => Err(err),
        },
    }
}
