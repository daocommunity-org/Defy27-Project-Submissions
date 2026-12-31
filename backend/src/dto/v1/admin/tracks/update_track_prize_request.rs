//! Request body for `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`.

use serde::Deserialize;
use validator::Validate;

use crate::utils::serde::deserialize_nullable_option;

/// Partial update payload for a track prize tier (root `ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateTrackPrizeRequest {
    /// Optional updated prize label (`1..=120` chars after trimming).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub prize_name: Option<String>,
    /// Optional updated reward text (`1..=200` chars after trimming).
    #[validate(length(min = 1, max = 200, message = "Must be between 1 and 200 characters"))]
    pub prize: Option<String>,
    /// Optional updated description (`null` or blank clears; `<= 1000` chars).
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    pub description: Option<Option<String>>,
    /// Optional updated sort order ascending (`0..=10000`).
    #[validate(range(min = 0, max = 10000, message = "Must be between 0 and 10000"))]
    pub display_order: Option<i32>,
}
