//! Validates and normalizes `sponsorApplications` entries (`0..=10`, distinct `trackId`s).

use std::collections::HashSet;

use uuid::Uuid;

use crate::dto::v1::projects::SponsorApplicationInput;
use crate::errors::FieldError;
use crate::utils::validation::{validate_https_url, validate_optional_text};

const MAX_SPONSOR_APPS: usize = 10;
const MAX_CODE_REFS: usize = 5;

/// Validated sponsor application ready to persist into `project_sponsor_applications`.
pub struct NormalizedSponsorApp {
    /// Target `SPONSOR` track UUID.
    pub track_id: Uuid,
    /// Optional trimmed explanation (`<= 5000` chars).
    pub integration_explanation: Option<String>,
    /// Validated deduplicated HTTPS code reference URLs (`0..=5`).
    pub code_reference_urls: Vec<String>,
    /// Optional rating (`1..=10`).
    pub feedback_rating: Option<i16>,
    /// Optional trimmed feedback comment (`<= 2000` chars).
    pub feedback_comment: Option<String>,
}

/// Validates sponsor application inputs, checking uniqueness, lengths, URLs, and rating range.
pub fn normalize_sponsor_applications(
    items: Vec<SponsorApplicationInput>,
    fields: &mut Vec<FieldError>,
) -> Vec<NormalizedSponsorApp> {
    if items.len() > MAX_SPONSOR_APPS {
        fields.push(FieldError {
            path: "sponsorApplications".to_string(),
            code: "max_items".to_string(),
            message: format!("Must contain at most {MAX_SPONSOR_APPS} sponsor applications"),
        });
        return Vec::new();
    }

    let mut seen_tracks = HashSet::new();
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.into_iter().enumerate() {
        let prefix = format!("sponsorApplications[{idx}]");
        if !seen_tracks.insert(item.track_id) {
            fields.push(FieldError {
                path: format!("{prefix}.trackId"),
                code: "duplicate".to_string(),
                message: "Duplicate sponsor track application".to_string(),
            });
            continue;
        }

        let mut item_fields = Vec::new();
        let integration_explanation = validate_optional_text(
            item.integration_explanation,
            "integrationExplanation",
            5000,
            &mut item_fields,
        );
        let feedback_comment = validate_optional_text(
            item.feedback_comment,
            "feedbackComment",
            2000,
            &mut item_fields,
        );

        if let Some(rating) = item.feedback_rating
            && !(1..=10).contains(&rating)
        {
            item_fields.push(FieldError {
                path: "feedbackRating".to_string(),
                code: "range".to_string(),
                message: "Must be between 1 and 10".to_string(),
            });
        }

        let mut code_reference_urls = Vec::new();
        if let Some(urls) = item.code_reference_urls {
            if urls.len() > MAX_CODE_REFS {
                item_fields.push(FieldError {
                    path: "codeReferenceUrls".to_string(),
                    code: "max_items".to_string(),
                    message: format!("Must contain at most {MAX_CODE_REFS} URLs"),
                });
            } else {
                let mut seen_urls = HashSet::new();
                for (u_idx, raw_url) in urls.into_iter().enumerate() {
                    match validate_https_url(&raw_url) {
                        Ok(valid) => {
                            if seen_urls.insert(valid.clone()) {
                                code_reference_urls.push(valid);
                            }
                        }
                        Err(msg) => {
                            item_fields.push(FieldError {
                                path: format!("codeReferenceUrls[{u_idx}]"),
                                code: "url".to_string(),
                                message: msg.to_string(),
                            });
                        }
                    }
                }
            }
        }

        if !item_fields.is_empty() {
            for mut err in item_fields {
                err.path = format!("{prefix}.{}", err.path);
                fields.push(err);
            }
            continue;
        }

        out.push(NormalizedSponsorApp {
            track_id: item.track_id,
            integration_explanation,
            code_reference_urls,
            feedback_rating: item.feedback_rating,
            feedback_comment,
        });
    }
    out
}
