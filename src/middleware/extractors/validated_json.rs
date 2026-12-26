//! Custom Axum JSON extractor with recursive `validator` payload validation.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use serde::de::DeserializeOwned;
use validator::{Validate, ValidationErrors, ValidationErrorsKind};

use crate::errors::{AppError, FieldError};

/// Extracts a JSON body (`application/json`) and validates it using `validator::Validate`.
///
/// - Deserialization / syntax / unknown-field errors map to `400 BAD_REQUEST`.
/// - Validation rule failures (including nested structs and lists) map to `422 VALIDATION_FAILED` with structured `fields[]`.
pub struct ValidatedJson<T>(pub T);

fn collect_validation_errors(prefix: &str, errs: &ValidationErrors, out: &mut Vec<FieldError>) {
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

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) =
            Json::<T>::from_request(req, state)
                .await
                .map_err(|rejection: JsonRejection| {
                    if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                        AppError::PayloadTooLarge(rejection.body_text())
                    } else {
                        AppError::BadRequest(rejection.body_text())
                    }
                })?;

        value.validate().map_err(|errs| {
            let mut fields = Vec::new();
            collect_validation_errors("", &errs, &mut fields);
            AppError::ValidationFailed {
                message: "Request validation failed".to_string(),
                fields,
            }
        })?;

        Ok(Self(value))
    }
}
