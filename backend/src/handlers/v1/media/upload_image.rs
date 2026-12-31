//! Handler for `POST /api/v1/media/images`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::{AppError, AppResult};
use crate::handlers::v1::media::extract_multipart_file;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedMultipart;
use crate::services::v1::media::upload_media;
use crate::state::AppState;
use crate::utils::storage::{MAX_IMAGE_UPLOAD_BYTES, MediaKind};

/// Validates a multipart image upload (PNG/JPEG/WebP, max `5 MiB`) and uploads it to R2/S3.
pub async fn upload_image_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedMultipart(multipart): ValidatedMultipart,
) -> AppResult<impl IntoResponse> {
    if state.storage.is_none() {
        return Err(AppError::ServiceUnavailable(
            "object storage is not configured".to_string(),
        ));
    }
    let bytes = extract_multipart_file(multipart, MAX_IMAGE_UPLOAD_BYTES).await?;
    let resp = upload_media(&state, &auth, MediaKind::Image, bytes).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}
