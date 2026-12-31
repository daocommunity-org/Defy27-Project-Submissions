//! Batch loader resolving track UUIDs into [`ProjectTrackSummaryDto`].

use std::collections::{HashMap, HashSet};

use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::dto::v1::projects::ProjectTrackSummaryDto;
use crate::errors::AppResult;
use crate::models::sponsors;
use crate::repositories::tracks as tracks_repo;

/// Loads track summaries (including sponsor name when sponsor-backed) keyed by track UUID.
pub async fn load_track_summaries_by_ids<C: ConnectionTrait>(
    db: &C,
    track_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, ProjectTrackSummaryDto>> {
    if track_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let unique_ids: Vec<Uuid> = track_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let track_rows = tracks_repo::list_tracks_by_ids(db, &unique_ids).await?;
    if track_rows.is_empty() {
        return Ok(HashMap::new());
    }

    let sponsor_ids: Vec<Uuid> = track_rows
        .iter()
        .filter_map(|t| t.sponsor_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let sponsor_rows = tracks_repo::list_sponsors_by_ids(db, &sponsor_ids).await?;
    let sponsor_map: HashMap<Uuid, sponsors::Model> =
        sponsor_rows.into_iter().map(|s| (s.id, s)).collect();

    let map = track_rows
        .into_iter()
        .map(|t| {
            let sponsor_name = t
                .sponsor_id
                .and_then(|sid| sponsor_map.get(&sid))
                .map(|s| s.name.clone());
            (
                t.id,
                ProjectTrackSummaryDto {
                    id: t.id,
                    name: t.name,
                    kind: t.kind,
                    sponsor_id: t.sponsor_id,
                    sponsor_name,
                },
            )
        })
        .collect();

    Ok(map)
}
