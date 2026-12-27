//! Tri-state nullable text validator for `PATCH` payloads (`omitted` / `null` / `"text"`).

use crate::errors::FieldError;
use crate::utils::validation::validate_optional_text;

/// Validates a nullable `Option<Option<String>>` text field for `PATCH` requests:
/// - `None` (omitted) -> `None`
/// - `Some(None)` (`null`) -> `Some(None)`
/// - `Some(Some(raw))` -> delegates to [`validate_optional_text`] (blank clears to `Some(None)`).
pub fn validate_nullable_text(
    raw: Option<Option<String>>,
    field_path: &'static str,
    max_chars: usize,
    fields: &mut Vec<FieldError>,
) -> Option<Option<String>> {
    match raw {
        None => None,
        Some(None) => Some(None),
        Some(Some(val)) => {
            let before = fields.len();
            let normalized = validate_optional_text(Some(val), field_path, max_chars, fields);
            if fields.len() > before {
                None
            } else {
                Some(normalized)
            }
        }
    }
}
