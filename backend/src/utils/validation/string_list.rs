//! Validates bounded lists of trimmed non-empty strings (no NUL bytes).

use crate::errors::FieldError;

/// Validates `items` has at most `max_items` entries, trimming each item and
/// rejecting empty entries, entries with NUL bytes, or entries longer than `max_len` chars.
pub fn validate_string_list(
    items: Vec<String>,
    field_path: &'static str,
    max_items: usize,
    max_len: usize,
    fields: &mut Vec<FieldError>,
) -> Vec<String> {
    if items.len() > max_items {
        fields.push(FieldError {
            path: field_path.to_string(),
            code: "length".to_string(),
            message: format!("Must contain at most {max_items} items"),
        });
        return Vec::new();
    }

    let mut out = Vec::with_capacity(items.len());
    for (idx, raw) in items.into_iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.contains('\0') {
            fields.push(FieldError {
                path: format!("{field_path}[{idx}]"),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            });
            continue;
        }
        if trimmed.is_empty() || trimmed.chars().count() > max_len {
            fields.push(FieldError {
                path: format!("{field_path}[{idx}]"),
                code: "length".to_string(),
                message: format!("Must be between 1 and {max_len} characters"),
            });
            continue;
        }
        out.push(trimmed.to_string());
    }
    out
}
