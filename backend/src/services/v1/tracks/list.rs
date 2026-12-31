//! Public paginated track listing service (`GET /api/v1/tracks`).

use std::collections::HashMap;

use uuid::Uuid;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::tracks::{ListTracksQuery, ListTracksResponse};
use crate::errors::{AppError, AppResult, FieldError};
use crate::models::track_prizes;
use crate::repositories::tracks as tracks_repo;
use crate::services::v1::tracks::build_track_dto;
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Lists tracks ordered by `(display_order, created_at, id)` with zero-N+1 sponsor and prize loading.
pub async fn list_tracks(
    state: &AppState,
    query: ListTracksQuery,
) -> AppResult<ListTracksResponse> {
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(25);
    validate_pagination(page, limit)?;
    if query.q.as_deref().is_some_and(|s| s.contains('\0')) {
        return Err(AppError::ValidationFailed {
            message: "Invalid search query".to_string(),
            fields: vec![FieldError {
                path: "q".to_string(),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            }],
        });
    }

    let filter = tracks_repo::TrackListFilter {
        kind: query.kind,
        sponsor_id: query.sponsor_id,
        q: query.q,
        page,
        limit,
    };

    let (track_rows, total) = tracks_repo::list_tracks(&state.db, &filter).await?;
    let track_ids: Vec<Uuid> = track_rows.iter().map(|t| t.id).collect();
    let sponsor_ids: Vec<Uuid> = {
        let mut ids: Vec<Uuid> = track_rows.iter().filter_map(|t| t.sponsor_id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };

    let prize_rows = tracks_repo::list_prizes_by_track_ids(&state.db, &track_ids).await?;
    let sponsor_rows = tracks_repo::list_sponsors_by_ids(&state.db, &sponsor_ids).await?;

    let mut prizes_by_track: HashMap<Uuid, Vec<track_prizes::Model>> = HashMap::new();
    for prize in prize_rows {
        prizes_by_track
            .entry(prize.track_id)
            .or_default()
            .push(prize);
    }

    let sponsors_by_id: HashMap<Uuid, _> = sponsor_rows.into_iter().map(|s| (s.id, s)).collect();

    let items = track_rows
        .into_iter()
        .map(|track| {
            let sponsor = track
                .sponsor_id
                .and_then(|sid| sponsors_by_id.get(&sid).cloned());
            let prizes = prizes_by_track.remove(&track.id).unwrap_or_default();
            build_track_dto(track, sponsor, prizes)
        })
        .collect();

    Ok(ListTracksResponse {
        items,
        pagination: PaginationDto::new(page, limit, total),
    })
}
