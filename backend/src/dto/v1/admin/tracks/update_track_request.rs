//! Request body for `PATCH /api/v1/admin/tracks/{track_id}`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::dto::v1::tracks::TrackResourceDto;
use crate::models::enums::TrackKind;
use crate::utils::serde::{deserialize_nullable_option, deserialize_nullable_uuid};

/// Partial update payload for a hackathon track (root `ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateTrackRequest {
    /// Optional updated track name (`1..=120` chars after trimming).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub name: Option<String>,
    /// Optional updated track category (`MAIN` or `SPONSOR`).
    pub kind: Option<TrackKind>,
    /// Optional updated sponsor UUID (`null` clears; required when effective kind is `SPONSOR`).
    #[serde(default, deserialize_with = "deserialize_nullable_uuid")]
    pub sponsor_id: Option<Option<Uuid>>,
    /// Optional updated description (`null` or blank clears; `<= 10000` chars).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub description: Option<Option<String>>,
    /// Optional updated qualification requirements (`[]` clears; `<= 20` items, `1..=500` chars each).
    pub qualification_requirements: Option<Vec<String>>,
    /// Optional updated bonus / extra-points criteria (`[]` clears; `<= 20` items, `1..=500` chars each).
    pub extra_points: Option<Vec<String>>,
    /// Optional updated links and resources (`[]` clears; `<= 20` items, `https://` URLs).
    pub resources: Option<Vec<TrackResourceDto>>,
    /// Optional updated sort order ascending (`0..=10000`).
    #[validate(range(min = 0, max = 10000, message = "Must be between 0 and 10000"))]
    pub display_order: Option<i32>,
}
