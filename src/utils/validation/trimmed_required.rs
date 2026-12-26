//! Trimmed non-empty string validator rejecting NUL bytes (`\0`).

use crate::errors::FieldError;

/// Validates an optional string field after trimming whitespace:
/// rejects NUL bytes (`\0`) and values outside `1..=max_chars` scalar values.
pub fn validate_trimmed_required(
    value: Option<String>,
    field_path: &'static str,
    max_chars: usize,
    fields: &mut Vec<FieldError>,
) -> Option<String> {
    match value {
        Some(raw) => {
            if raw.contains('\0') {
                fields.push(FieldError {
                    path: field_path.to_string(),
                    code: "invalid_char".to_string(),
                    message: "Must not contain NUL bytes".to_string(),
                });
                return None;
            }
            let trimmed = raw.trim().to_string();
            let char_len = trimmed.chars().count();
            if char_len == 0 || char_len > max_chars {
                fields.push(FieldError {
                    path: field_path.to_string(),
                    code: "length".to_string(),
                    message: format!("Must be between 1 and {max_chars} characters"),
                });
                None
            } else {
                Some(trimmed)
            }
        }
        None => None,
    }
}
