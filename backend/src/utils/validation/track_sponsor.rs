//! Validates the `TrackKind` / `sponsor_id` invariant.

use uuid::Uuid;

use crate::errors::{AppError, AppResult, FieldError};
use crate::models::enums::TrackKind;

/// Enforces `MAIN` => `sponsor_id` is `None` and `SPONSOR` => `sponsor_id` is `Some`.
pub fn validate_track_kind_and_sponsor(kind: TrackKind, sponsor_id: Option<Uuid>) -> AppResult<()> {
    match (kind, sponsor_id) {
        (TrackKind::Main, None) | (TrackKind::Sponsor, Some(_)) => Ok(()),
        (TrackKind::Main, Some(_)) => Err(AppError::ValidationFailed {
            message: "Invalid track sponsor linkage".to_string(),
            fields: vec![FieldError {
                path: "sponsorId".to_string(),
                code: "forbidden_for_kind".to_string(),
                message: "sponsorId must be omitted or null for MAIN tracks".to_string(),
            }],
        }),
        (TrackKind::Sponsor, None) => Err(AppError::ValidationFailed {
            message: "Invalid track sponsor linkage".to_string(),
            fields: vec![FieldError {
                path: "sponsorId".to_string(),
                code: "required_for_kind".to_string(),
                message: "sponsorId is required for SPONSOR tracks".to_string(),
            }],
        }),
    }
}
