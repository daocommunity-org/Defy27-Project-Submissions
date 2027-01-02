//! Assembles a [`TrackDto`] from persisted track, optional sponsor, and ordered prize rows.

use crate::dto::v1::tracks::{TrackDto, TrackPrizeDto, TrackSponsorDto};
use crate::models::{sponsors, track_prizes, tracks};

/// Builds a public-safe [`TrackDto`] from model records.
pub fn build_track_dto(
    track: tracks::Model,
    sponsor: Option<sponsors::Model>,
    prizes: Vec<track_prizes::Model>,
) -> TrackDto {
    TrackDto {
        id: track.id,
        name: track.name,
        kind: track.kind,
        sponsor: sponsor.map(TrackSponsorDto::from),
        description: track.description,
        qualification_requirements: serde_json::from_value(track.qualification_requirements)
            .unwrap_or_default(),
        extra_points: serde_json::from_value(track.extra_points).unwrap_or_default(),
        resources: serde_json::from_value(track.resources).unwrap_or_default(),
        display_order: track.display_order,
        prizes: prizes.into_iter().map(TrackPrizeDto::from).collect(),
        created_at: track.created_at,
        updated_at: track.updated_at,
    }
}
