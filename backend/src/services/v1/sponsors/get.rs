//! Public sponsor detail service (`GET /api/v1/sponsors/{sponsor_id}`).

use std::collections::HashMap;

use uuid::Uuid;

use crate::dto::v1::sponsors::{PublicSponsorDetailDto, PublicSponsorDto, PublicSponsorTrackDto};
use crate::dto::v1::tracks::TrackPrizeDto;
use crate::errors::{AppError, AppResult};
use crate::models::track_prizes;
use crate::repositories::sponsors as sponsors_repo;
use crate::repositories::tracks as tracks_repo;
use crate::state::AppState;

/// Fetches public details of a sponsor organization along with its `SPONSOR` tracks and prizes.
pub async fn get_public_sponsor(
    state: &AppState,
    sponsor_id: Uuid,
) -> AppResult<PublicSponsorDetailDto> {
    let sponsor = sponsors_repo::find_sponsor_by_id(&state.db, sponsor_id)
        .await?
        .ok_or_else(|| AppError::NotFound("sponsor not found".to_string()))?;

    let track_rows = tracks_repo::list_tracks_by_sponsor_id(&state.db, sponsor.id).await?;
    let track_ids: Vec<Uuid> = track_rows.iter().map(|t| t.id).collect();
    let prize_rows = tracks_repo::list_prizes_by_track_ids(&state.db, &track_ids).await?;

    let mut prizes_by_track: HashMap<Uuid, Vec<track_prizes::Model>> = HashMap::new();
    for prize in prize_rows {
        prizes_by_track
            .entry(prize.track_id)
            .or_default()
            .push(prize);
    }

    let tracks = track_rows
        .into_iter()
        .map(|track| {
            let prizes = prizes_by_track
                .remove(&track.id)
                .unwrap_or_default()
                .into_iter()
                .map(TrackPrizeDto::from)
                .collect();
            PublicSponsorTrackDto {
                id: track.id,
                name: track.name,
                description: track.description,
                qualification_requirements: serde_json::from_value(
                    track.qualification_requirements,
                )
                .unwrap_or_default(),
                extra_points: serde_json::from_value(track.extra_points).unwrap_or_default(),
                resources: serde_json::from_value(track.resources).unwrap_or_default(),
                display_order: track.display_order,
                prizes,
            }
        })
        .collect();

    Ok(PublicSponsorDetailDto {
        sponsor: PublicSponsorDto::from(sponsor),
        tracks,
    })
}
