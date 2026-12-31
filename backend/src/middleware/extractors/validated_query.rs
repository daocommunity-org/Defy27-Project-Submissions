//! Custom Axum query extractor mapping parse errors to `400` and validation failures to `422`.

use axum::extract::rejection::QueryRejection;
use axum::extract::{FromRequestParts, Query};
use axum::http::request::Parts;
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::errors::AppError;
use crate::utils::validation::collect_validation_errors;

/// Extracts typed query parameters, validates them with `validator::Validate`, and converts
/// parse/type rejections into [`AppError::BadRequest`] (`400`) and rule failures into
/// [`AppError::ValidationFailed`] (`422`) with `fields[]`.
pub struct ValidatedQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(value) = Query::<T>::from_request_parts(parts, state)
            .await
            .map_err(|rejection: QueryRejection| AppError::BadRequest(rejection.body_text()))?;

        value.validate().map_err(|errs| {
            let mut fields = Vec::new();
            collect_validation_errors("", &errs, &mut fields);
            AppError::ValidationFailed {
                message: "Query validation failed".to_string(),
                fields,
            }
        })?;

        Ok(Self(value))
    }
}
