//! Public single-track lookup service (`GET /api/v1/tracks/{track_id}`).

use uuid::Uuid;

use crate::dto::v1::tracks::TrackDto;
use crate::errors::{AppError, AppResult};
use crate::repositories::sponsors as sponsors_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::v1::tracks::build_track_dto;
use crate::state::AppState;

/// Fetches a single track by UUID with its optional sponsor summary and ordered prizes.
pub async fn get_track(state: &AppState, track_id: Uuid) -> AppResult<TrackDto> {
    let track = tracks_repo::find_track_by_id(&state.db, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    let sponsor = match track.sponsor_id {
        Some(sid) => sponsors_repo::find_sponsor_by_id(&state.db, sid).await?,
        None => None,
    };
    let prizes = tracks_repo::list_prizes_by_track_ids(&state.db, &[track.id]).await?;

    Ok(build_track_dto(track, sponsor, prizes))
}
