//! Recursively flattens `validator::ValidationErrors` into [`FieldError`] entries.

use validator::{ValidationErrors, ValidationErrorsKind};

use crate::errors::FieldError;

/// Appends structured field, nested struct, and list item validation errors into `out`.
pub fn collect_validation_errors(prefix: &str, errs: &ValidationErrors, out: &mut Vec<FieldError>) {
    for (field, kind) in errs.errors() {
        let path = if prefix.is_empty() {
            field.to_string()
        } else {
            format!("{prefix}.{field}")
        };

        match kind {
            ValidationErrorsKind::Field(field_errors) => {
                for err in field_errors {
                    let message = err
                        .message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("Invalid value for `{path}`"));
                    out.push(FieldError {
                        path: path.clone(),
                        code: err.code.to_string(),
                        message,
                    });
                }
            }
            ValidationErrorsKind::Struct(nested) => {
                collect_validation_errors(&path, nested, out);
            }
            ValidationErrorsKind::List(items) => {
                for (idx, nested) in items {
                    let item_path = format!("{path}[{idx}]");
                    collect_validation_errors(&item_path, nested, out);
                }
            }
        }
    }
}
