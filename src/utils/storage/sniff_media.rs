//! Strict magic-byte sniffing and validation for uploaded images and videos.

use crate::errors::{AppError, AppResult, FieldError};
use crate::utils::storage::media_kind::{MediaKind, ValidatedMedia};

const VALID_MP4_BRANDS: &[[u8; 4]] = &[
    *b"isom", *b"iso2", *b"mp41", *b"mp42", *b"avc1", *b"M4V ", *b"qt  ", *b"dash", *b"msnv",
];

fn sniff_image(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("image/png", "png"))
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        Some(("image/jpeg", "jpg"))
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(("image/webp", "webp"))
    } else {
        None
    }
}

fn sniff_video(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand: [u8; 4] = bytes[8..12].try_into().ok()?;
        if VALID_MP4_BRANDS.contains(&brand) {
            return Some(("video/mp4", "mp4"));
        }
        None
    } else if bytes.starts_with(b"\x1A\x45\xDF\xA3") {
        Some(("video/webm", "webm"))
    } else {
        None
    }
}

/// Validates non-empty size bounds and inspects actual file magic bytes,
/// ignoring untrusted client `Content-Type` headers and filenames.
///
/// - `Image`: accepts PNG, JPEG, WebP up to `5 MiB` (rejects SVG, HTML, GIF, etc.).
/// - `Video`: accepts MP4 (known `ftyp` brands) and WebM up to `50 MiB`.
pub fn sniff_and_validate_media(
    bytes: Vec<u8>,
    expected_kind: MediaKind,
) -> AppResult<ValidatedMedia> {
    if bytes.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Uploaded file is empty".to_string(),
            fields: vec![FieldError {
                path: "file".to_string(),
                code: "empty_file".to_string(),
                message: "File must not be empty".to_string(),
            }],
        });
    }

    let max_bytes = expected_kind.max_bytes();
    if bytes.len() > max_bytes {
        return Err(AppError::PayloadTooLarge(format!(
            "file exceeds maximum allowed size of {max_bytes} bytes"
        )));
    }

    let detected = match expected_kind {
        MediaKind::Image => sniff_image(&bytes),
        MediaKind::Video => sniff_video(&bytes),
    };

    let (mime_type, extension) = detected.ok_or_else(|| AppError::ValidationFailed {
        message: "Unsupported or invalid media file format".to_string(),
        fields: vec![FieldError {
            path: "file".to_string(),
            code: "unsupported_media_type".to_string(),
            message: match expected_kind {
                MediaKind::Image => "Only valid PNG, JPEG, and WebP images are allowed".to_string(),
                MediaKind::Video => "Only valid MP4 and WebM videos are allowed".to_string(),
            },
        }],
    })?;

    Ok(ValidatedMedia {
        kind: expected_kind,
        mime_type,
        extension,
        bytes,
    })
}
