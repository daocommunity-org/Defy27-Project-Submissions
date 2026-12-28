//! Trimmed tag-list normalizer rejecting NUL bytes, blanks, overlong items, and excess count.

use std::collections::HashSet;

use crate::errors::FieldError;

/// Normalizes a list of string tags: enforces `<= max_items`, trims each entry, rejects NUL bytes,
/// blank entries, and entries exceeding `max_chars`, and deduplicates case-insensitively.
pub fn normalize_tag_list(
    tags: Vec<String>,
    field_path: &str,
    max_items: usize,
    max_chars: usize,
    fields: &mut Vec<FieldError>,
) -> Vec<String> {
    if tags.len() > max_items {
        fields.push(FieldError {
            path: field_path.to_string(),
            code: "max_items".to_string(),
            message: format!("Must contain at most {max_items} items"),
        });
        return Vec::new();
    }

    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(tags.len());
    for (idx, raw) in tags.into_iter().enumerate() {
        if raw.contains('\0') {
            fields.push(FieldError {
                path: format!("{field_path}[{idx}]"),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            });
            continue;
        }
        let trimmed = raw.trim().to_string();
        let len = trimmed.chars().count();
        if len == 0 || len > max_chars {
            fields.push(FieldError {
                path: format!("{field_path}[{idx}]"),
                code: "length".to_string(),
                message: format!("Must be between 1 and {max_chars} characters"),
            });
            continue;
        }
        if seen.insert(trimmed.to_lowercase()) {
            out.push(trimmed);
        }
    }
    out
}
