//! Custom Axum multipart extractor mapping `MultipartRejection` into JSON `ErrorEnvelope`.

use axum::extract::{FromRequest, Multipart, Request};

use crate::errors::AppError;

/// Wraps Axum's [`Multipart`] extractor so missing/invalid boundaries or non-multipart
/// `Content-Type` headers return a structured `400 BAD_REQUEST` JSON envelope instead of
/// raw `text/plain`.
pub struct ValidatedMultipart(pub Multipart);

impl<S> FromRequest<S> for ValidatedMultipart
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let multipart = Multipart::from_request(req, state)
            .await
            .map_err(|rejection| AppError::BadRequest(rejection.body_text()))?;
        Ok(Self(multipart))
    }
}
