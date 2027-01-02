//! Strict magic-byte sniffing and validation for uploaded images and videos.

use crate::errors::{AppError, AppResult, FieldError};
use crate::utils::storage::media_kind::{MediaKind, ValidatedMedia};

const VALID_MP4_BRANDS: &[[u8; 4]] = &[
    *b"isom", *b"iso2", *b"mp41", *b"mp42", *b"avc1", *b"M4V ", *b"dash", *b"msnv",
];

fn sniff_image(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    // PNG: 8-byte signature + 4-byte IHDR length + "IHDR" chunk type (min 24 bytes for IHDR header).
    if bytes.len() >= 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"IHDR" {
        Some(("image/png", "png"))
    } else if bytes.len() >= 12
        && bytes.starts_with(b"\xFF\xD8\xFF")
        && bytes[3] >= 0xC0
        && bytes.ends_with(b"\xFF\xD9")
    {
        Some(("image/jpeg", "jpg"))
    } else if bytes.len() >= 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let riff_size = u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize;
        if riff_size < 8 || riff_size.checked_add(8) != Some(bytes.len()) {
            return None;
        }
        let min_len = match &bytes[12..16] {
            b"VP8X" => 30,
            b"VP8 " => 26,
            b"VP8L" => 25,
            _ => return None,
        };
        (bytes.len() >= min_len).then_some(("image/webp", "webp"))
    } else {
        None
    }
}

fn has_webm_doctype(bytes: &[u8]) -> bool {
    let header = &bytes[..bytes.len().min(64)];
    // EBML DocType element ID is 0x42 0x82, followed by VINT length 0x84 (4 bytes) and "webm".
    header.windows(7).any(|w| w == b"\x42\x82\x84webm")
}

fn sniff_video(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 16 && &bytes[4..8] == b"ftyp" {
        let box_size = u32::from_be_bytes(bytes[0..4].try_into().ok()?) as usize;
        let valid_box_size = box_size == 1 || (box_size >= 16 && box_size <= bytes.len());
        let brand: [u8; 4] = bytes[8..12].try_into().ok()?;
        if valid_box_size && VALID_MP4_BRANDS.contains(&brand) {
            return Some(("video/mp4", "mp4"));
        }
        None
    } else if bytes.starts_with(b"\x1A\x45\xDF\xA3") && has_webm_doctype(bytes) {
        Some(("video/webm", "webm"))
    } else {
        None
    }
}

/// Validates non-empty size bounds and inspects actual file structure/magic bytes,
/// ignoring untrusted client `Content-Type` headers and filenames.
///
/// - `Image`: accepts PNG (with `IHDR`), JPEG (valid marker), and WebP (`VP8 `/`VP8L`/`VP8X`)
///   up to `5 MiB` (rejects SVG, HTML, GIF, executables, truncated headers).
/// - `Video`: accepts MP4 (valid `ftyp` box size & brand allowlist) and WebM (EBML DocType `"webm"`)
///   up to `50 MiB`.
pub fn sniff_and_validate_media(
    bytes: Vec<u8>,
    expected_kind: MediaKind,
) -> AppResult<ValidatedMedia> {
    sniff_and_validate_media_with_options(bytes, expected_kind, false)
}

/// Validates media bytes with optional WebP-only enforcement for image uploads.
pub fn sniff_and_validate_media_with_options(
    bytes: Vec<u8>,
    expected_kind: MediaKind,
    webp_only_images: bool,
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
        MediaKind::Image => {
            sniff_image(&bytes).filter(|(mime, _)| !webp_only_images || *mime == "image/webp")
        }
        MediaKind::Video => sniff_video(&bytes),
    };

    let (mime_type, extension) = detected.ok_or_else(|| AppError::ValidationFailed {
        message: "Unsupported or invalid media file format".to_string(),
        fields: vec![FieldError {
            path: "file".to_string(),
            code: "unsupported_media_type".to_string(),
            message: match (expected_kind, webp_only_images) {
                (MediaKind::Image, true) => "Only valid WebP images are allowed".to_string(),
                (MediaKind::Image, false) => {
                    "Only valid PNG, JPEG, and WebP images are allowed".to_string()
                }
                (MediaKind::Video, _) => "Only valid MP4 and WebM videos are allowed".to_string(),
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
