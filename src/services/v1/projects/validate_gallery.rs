//! Validates and normalizes `galleryImages` entries (`0..=6` HTTPS URLs + optional captions).

use crate::dto::v1::projects::GalleryImageDto;
use crate::errors::FieldError;
use crate::utils::validation::{validate_https_url, validate_optional_text};

const MAX_GALLERY_IMAGES: usize = 6;
const MAX_CAPTION_CHARS: usize = 200;

/// Normalizes gallery screenshot items, recording any invalid entries into `fields`.
pub fn normalize_gallery_images(
    items: Vec<GalleryImageDto>,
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
    for (idx, item) in items.into_iter().enumerate() {
        let url = match validate_https_url(&item.url) {
            Ok(u) => u,
            Err(msg) => {
                fields.push(FieldError {
                    path: format!("galleryImages[{idx}].url"),
                    code: "url".to_string(),
                    message: msg.to_string(),
                });
                continue;
            }
        };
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
