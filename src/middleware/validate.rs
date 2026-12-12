//! Custom Axum JSON extractor with `validator` payload validation.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::errors::{AppError, FieldError};

/// Extracts a JSON body (`application/json`) and validates it using `validator::Validate`.
///
/// - Deserialization / syntax / unknown-field errors map to `400 BAD_REQUEST`.
/// - Validation rule failures map to `422 VALIDATION_FAILED` with structured `fields[]`.
pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|rejection: JsonRejection| AppError::BadRequest(rejection.body_text()))?;

        value.validate().map_err(|errs| {
            let mut fields = Vec::new();
            for (field, field_errors) in errs.field_errors() {
                for err in field_errors {
                    let message = err
                        .message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("Invalid value for `{field}`"));
                    fields.push(FieldError {
                        path: field.to_string(),
                        code: err.code.to_string(),
                        message,
                    });
                }
            }
            AppError::ValidationFailed {
                message: "Request validation failed".to_string(),
                fields,
            }
        })?;

        Ok(Self(value))
    }
}
