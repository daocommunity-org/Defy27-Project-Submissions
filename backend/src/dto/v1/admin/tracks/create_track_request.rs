//! Request body for `POST /api/v1/admin/tracks`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::dto::v1::tracks::TrackResourceDto;
use crate::models::enums::TrackKind;

/// Payload for creating a `MAIN` or `SPONSOR` track (root `ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateTrackRequest {
    /// Track name (`1..=120` chars after trimming, case-insensitive unique).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub name: String,
    /// Track category (`MAIN` or `SPONSOR`).
    pub kind: TrackKind,
    /// Sponsor organization UUID (required iff `kind == SPONSOR`).
    pub sponsor_id: Option<Uuid>,
    /// Optional track description (`<= 10000` chars, Markdown supported).
    #[validate(length(max = 10000, message = "Must be at most 10000 characters"))]
    pub description: Option<String>,
    /// Optional bullet list of qualification requirements (`<= 20` items, `1..=500` chars each).
    #[serde(default)]
    #[validate(length(max = 20, message = "Must contain at most 20 items"))]
    pub qualification_requirements: Vec<String>,
    /// Optional bullet list of bonus / extra-points criteria (`<= 20` items, `1..=500` chars each).
    #[serde(default)]
    #[validate(length(max = 20, message = "Must contain at most 20 items"))]
    pub extra_points: Vec<String>,
    /// Optional links and resources (`<= 20` items, `https://` URLs).
    #[serde(default)]
    #[validate(length(max = 20, message = "Must contain at most 20 items"))]
    pub resources: Vec<TrackResourceDto>,
    /// Optional sort order ascending (`0..=10000`, defaults to `0`).
    #[validate(range(min = 0, max = 10000, message = "Must be between 0 and 10000"))]
    pub display_order: Option<i32>,
}
