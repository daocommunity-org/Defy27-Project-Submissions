//! Request body for `POST /api/v1/admin/tracks/{track_id}/prizes`.

use serde::Deserialize;
use validator::Validate;

/// Payload for adding a prize tier under a track (root `ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateTrackPrizeRequest {
    /// Prize label (`1..=120` chars after trimming, unique within track).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub prize_name: String,
    /// Reward text (`1..=200` chars after trimming, e.g. `"$5,000"` or `"$2,000 Credits"`).
    #[validate(length(min = 1, max = 200, message = "Must be between 1 and 200 characters"))]
    pub prize: String,
    /// Optional description (`<= 1000` chars).
    #[validate(length(max = 1000, message = "Must be at most 1000 characters"))]
    pub description: Option<String>,
    /// Optional sort order ascending (`0..=10000`, defaults to `0`).
    #[validate(range(min = 0, max = 10000, message = "Must be between 0 and 10000"))]
    pub display_order: Option<i32>,
}
