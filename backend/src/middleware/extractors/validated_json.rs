//! Custom Axum JSON extractor with recursive `validator` payload validation.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::errors::AppError;
use crate::utils::validation::collect_validation_errors;

/// Extracts a JSON body (`application/json`) and validates it using `validator::Validate`.
///
/// - Deserialization / syntax / unknown-field errors map to `400 BAD_REQUEST`.
/// - Oversized streaming/chunked bodies map to `413 PAYLOAD_TOO_LARGE`.
/// - Validation rule failures (including nested structs and lists) map to `422 VALIDATION_FAILED` with structured `fields[]`.
pub struct ValidatedJson<T>(pub T);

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
