//! Optional text validator trimming whitespace, rejecting NUL bytes, and capping length.

use crate::errors::FieldError;

/// Validates an optional text field: trims whitespace, maps blank strings to `None`,
/// rejects NUL bytes (`\0`), and enforces `<= max_chars` scalar values.
pub fn validate_optional_text(
    raw: Option<String>,
    field_path: &'static str,
    max_chars: usize,
    fields: &mut Vec<FieldError>,
) -> Option<String> {
    let raw = raw?;
    if raw.contains('\0') {
        fields.push(FieldError {
            path: field_path.to_string(),
            code: "invalid_char".to_string(),
            message: "Must not contain NUL bytes".to_string(),
        });
        return None;
    }
    let trimmed = raw.trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().count() > max_chars {
        fields.push(FieldError {
            path: field_path.to_string(),
            code: "length".to_string(),
            message: format!("Must be at most {max_chars} characters"),
        });
        return None;
    }
    Some(trimmed)
}
