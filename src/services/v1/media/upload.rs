//! Validates uploaded media bytes strictly by magic bytes and stores them in R2/S3.

use uuid::Uuid;

use crate::dto::v1::media::MediaUploadResponse;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::state::AppState;
use crate::utils::storage::{MediaKind, sniff_and_validate_media_with_options};

/// Validates `bytes` strictly against `expected_kind` magic bytes and size caps,
/// generates a safe server-controlled object key, uploads to S3/R2, and returns
/// [`MediaUploadResponse`].
///
/// Fails closed with `503 SERVICE_UNAVAILABLE` if object storage is unconfigured.
pub async fn upload_media(
    state: &AppState,
    auth: &AuthContext,
    expected_kind: MediaKind,
    bytes: Vec<u8>,
) -> AppResult<MediaUploadResponse> {
    let storage = state
        .storage
        .as_ref()
        .ok_or_else(|| AppError::ServiceUnavailable("object storage is not configured".into()))?;

    let validated = sniff_and_validate_media_with_options(
        bytes,
        expected_kind,
        state.config.media_images_webp_only,
    )?;
    let size_bytes = validated.bytes.len();
    let key = format!(
        "{}/{}/{}.{}",
        validated.kind.key_prefix(),
        auth.user.id,
        Uuid::new_v4(),
        validated.extension
    );

    let url = storage
        .put_object(&key, validated.mime_type, validated.bytes)
        .await?;

    Ok(MediaUploadResponse {
        key,
        url,
        content_type: validated.mime_type.to_string(),
        size_bytes,
        kind: validated.kind,
    })
}
