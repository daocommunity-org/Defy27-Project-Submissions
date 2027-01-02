//! Validates bounded lists of labeled `https://` track resources.

use crate::dto::v1::tracks::TrackResourceDto;
use crate::errors::FieldError;
use crate::utils::validation::validate_https_url;

const MAX_RESOURCES: usize = 20;
const MAX_LABEL_LEN: usize = 120;

/// Validates up to 20 labeled `https://` track resource links.
pub fn validate_track_resources(
    items: Vec<TrackResourceDto>,
    fields: &mut Vec<FieldError>,
) -> Vec<TrackResourceDto> {
    if items.len() > MAX_RESOURCES {
        fields.push(FieldError {
            path: "resources".to_string(),
            code: "length".to_string(),
            message: format!("Must contain at most {MAX_RESOURCES} items"),
        });
        return Vec::new();
    }

    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.into_iter().enumerate() {
        let label = item.label.trim();
        let mut valid = true;

        if label.contains('\0') {
            fields.push(FieldError {
                path: format!("resources[{idx}].label"),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            });
            valid = false;
        } else if label.is_empty() || label.chars().count() > MAX_LABEL_LEN {
            fields.push(FieldError {
                path: format!("resources[{idx}].label"),
                code: "length".to_string(),
                message: format!("Must be between 1 and {MAX_LABEL_LEN} characters"),
            });
            valid = false;
        }

        let url = match validate_https_url(&item.url) {
            Ok(normalized) => Some(normalized),
            Err(msg) => {
                fields.push(FieldError {
                    path: format!("resources[{idx}].url"),
                    code: "url".to_string(),
                    message: msg.to_string(),
                });
                valid = false;
                None
            }
        };

        if valid && let Some(url) = url {
            out.push(TrackResourceDto {
                label: label.to_string(),
                url,
            });
        }
    }
    out
}
