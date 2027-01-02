//! Validates and normalizes `galleryImages` entries (`0..=6` HTTPS URLs + optional captions).

use std::collections::HashSet;

use crate::dto::v1::projects::GalleryImageDto;
use crate::errors::FieldError;
use crate::utils::validation::{validate_https_url, validate_optional_text};

const MAX_GALLERY_IMAGES: usize = 6;
const MAX_CAPTION_CHARS: usize = 200;

/// Normalizes gallery screenshot items, recording any invalid or duplicate entries into `fields`.
///
/// When `dev_media_prefix` is `Some` (only in `APP_ENV=development`), URLs starting with that
/// configured storage prefix are allowed over `http://` so local MinIO uploads can be saved.
pub fn normalize_gallery_images(
    items: Vec<GalleryImageDto>,
    dev_media_prefix: Option<&str>,
    fields: &mut Vec<FieldError>,
) -> Vec<GalleryImageDto> {
    if items.len() > MAX_GALLERY_IMAGES {
        fields.push(FieldError {
            path: "galleryImages".to_string(),
            code: "max_items".to_string(),
            message: format!("Must contain at most {MAX_GALLERY_IMAGES} images"),
        });
        return Vec::new();
    }

    let mut out = Vec::with_capacity(items.len());
    let mut seen_urls = HashSet::with_capacity(items.len());
    for (idx, item) in items.into_iter().enumerate() {
        let trimmed_url = item.url.trim();
        let url = if let Some(prefix) = dev_media_prefix
            && trimmed_url.starts_with(prefix)
            && trimmed_url.len() > prefix.len()
            && !trimmed_url
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
            && trimmed_url.len() <= 2048
        {
            trimmed_url.to_string()
        } else {
            match validate_https_url(&item.url) {
                Ok(u) => u,
                Err(msg) => {
                    fields.push(FieldError {
                        path: format!("galleryImages[{idx}].url"),
                        code: "url".to_string(),
                        message: msg.to_string(),
                    });
                    continue;
                }
            }
        };

        if !seen_urls.insert(url.clone()) {
            fields.push(FieldError {
                path: format!("galleryImages[{idx}].url"),
                code: "duplicate".to_string(),
                message: "Duplicate gallery image URL".to_string(),
            });
            continue;
        }

        let caption_before = fields.len();
        let caption = validate_optional_text(item.caption, "caption", MAX_CAPTION_CHARS, fields);
        if fields.len() > caption_before
            && let Some(last) = fields.last_mut()
        {
            last.path = format!("galleryImages[{idx}].caption");
            continue;
        }
        out.push(GalleryImageDto { url, caption });
    }
    out
}
