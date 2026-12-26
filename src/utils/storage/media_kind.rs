//! Media category enum, validated payload struct, and upload size constants.

use serde::{Deserialize, Serialize};

/// Maximum decoded image file size accepted by the backend (`5 MiB`).
pub const MAX_IMAGE_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

/// Maximum decoded video file size accepted by the backend (`50 MiB`).
pub const MAX_VIDEO_UPLOAD_BYTES: usize = 50 * 1024 * 1024;

/// Supported uploaded media categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaKind {
    /// Raster images (PNG, JPEG, WebP).
    Image,
    /// Video clips (MP4, WebM).
    Video,
}

impl MediaKind {
    /// Returns the safe server-controlled object key prefix (`images` or `videos`).
    pub const fn key_prefix(self) -> &'static str {
        match self {
            Self::Image => "images",
            Self::Video => "videos",
        }
    }

    /// Returns the maximum allowed file size in bytes for this media category.
    pub const fn max_bytes(self) -> usize {
        match self {
            Self::Image => MAX_IMAGE_UPLOAD_BYTES,
            Self::Video => MAX_VIDEO_UPLOAD_BYTES,
        }
    }
}

/// Media payload verified strictly by magic bytes (never client MIME/filename).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedMedia {
    /// Verified media category.
    pub kind: MediaKind,
    /// Canonical safe MIME type determined from file signatures.
    pub mime_type: &'static str,
    /// Canonical safe file extension determined from file signatures.
    pub extension: &'static str,
    /// Raw verified file bytes.
    pub bytes: Vec<u8>,
}
