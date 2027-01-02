//! Tri-state nullable URL validator using a caller-supplied URL check function.

use crate::errors::FieldError;

/// Validates a nullable `Option<Option<String>>` URL field for `PATCH` requests:
/// - `None` (omitted) -> `None`
/// - `Some(None)` (`null`) -> `Some(None)`
/// - `Some(Some(raw))` -> trims; blank clears to `Some(None)`; otherwise runs `checker`.
pub fn validate_nullable_custom_url(
    raw: Option<Option<String>>,
    field_path: &'static str,
    checker: impl Fn(&str) -> Result<String, &'static str>,
    fields: &mut Vec<FieldError>,
) -> Option<Option<String>> {
    match raw {
        None => None,
        Some(None) => Some(None),
        Some(Some(val)) => {
            let trimmed = val.trim();
            if trimmed.is_empty() {
                return Some(None);
            }
            match checker(trimmed) {
                Ok(normalized) => Some(Some(normalized)),
                Err(msg) => {
                    fields.push(FieldError {
                        path: field_path.to_string(),
                        code: "url".to_string(),
                        message: msg.to_string(),
                    });
                    None
                }
            }
        }
    }
}
