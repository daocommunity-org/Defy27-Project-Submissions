//! Response DTO for a prize tier under a hackathon track.

use serde::Serialize;
use uuid::Uuid;

use crate::models::track_prizes;

/// Prize tier returned under a track (and usable as winner tags on future submissions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackPrizeDto {
    /// Prize UUID.
    pub id: Uuid,
    /// Owning track UUID.
    pub track_id: Uuid,
    /// Prize label (e.g. `"1st Place"`, `"Best AI Hack"`).
    pub prize_name: String,
    /// Reward string (e.g. `"$5,000"`, `"$2,000 Cloud Credits"`).
    pub prize: String,
    /// Optional extra details or eligibility notes.
    pub description: Option<String>,
    /// Sort order ascending.
    pub display_order: i32,
}

impl From<track_prizes::Model> for TrackPrizeDto {
    fn from(model: track_prizes::Model) -> Self {
        Self {
            id: model.id,
            track_id: model.track_id,
            prize_name: model.prize_name,
            prize: model.prize,
            description: model.description,
            display_order: model.display_order,
        }
    }
}
