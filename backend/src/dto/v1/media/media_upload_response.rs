//! Response DTO for media upload endpoints (`/api/v1/media/{images,videos}`).

use serde::Serialize;

use crate::utils::storage::MediaKind;

/// Metadata returned after validating and uploading an image or video to R2/S3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUploadResponse {
    /// Server-generated object key inside the bucket.
    pub key: String,
    /// Public URL of the uploaded media object.
    pub url: String,
    /// Canonical MIME type verified from file magic bytes.
    pub content_type: String,
    /// Exact uploaded file size in bytes.
    pub size_bytes: usize,
    /// Verified media category (`IMAGE` or `VIDEO`).
    pub kind: MediaKind,
}
