//! Batch loader resolving `project_awards` into [`ProjectAwardDto`] grouped by `project_id`.

use std::collections::{HashMap, HashSet};

use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::dto::v1::projects::ProjectAwardDto;
use crate::errors::AppResult;
use crate::models::{sponsors, track_prizes, tracks};
use crate::repositories::projects as projects_repo;
use crate::repositories::tracks as tracks_repo;

/// Loads awarded prizes for every project in `project_ids` using batched SQL queries.
pub async fn load_awards_by_project_ids<C: ConnectionTrait>(
    db: &C,
    project_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, Vec<ProjectAwardDto>>> {
    if project_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let awards = projects_repo::list_awards_by_project_ids(db, project_ids).await?;
    if awards.is_empty() {
        return Ok(HashMap::new());
    }

    let prize_ids: Vec<Uuid> = awards
        .iter()
        .map(|a| a.prize_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let prizes = tracks_repo::list_prizes_by_ids(db, &prize_ids).await?;
    let prize_map: HashMap<Uuid, track_prizes::Model> =
        prizes.into_iter().map(|p| (p.id, p)).collect();

    let track_ids: Vec<Uuid> = prize_map
        .values()
        .map(|p| p.track_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let track_rows = tracks_repo::list_tracks_by_ids(db, &track_ids).await?;
    let track_map: HashMap<Uuid, tracks::Model> =
        track_rows.into_iter().map(|t| (t.id, t)).collect();

    let sponsor_ids: Vec<Uuid> = track_map
        .values()
        .filter_map(|t| t.sponsor_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let sponsor_rows = tracks_repo::list_sponsors_by_ids(db, &sponsor_ids).await?;
    let sponsor_map: HashMap<Uuid, sponsors::Model> =
        sponsor_rows.into_iter().map(|s| (s.id, s)).collect();

    let mut grouped: HashMap<Uuid, Vec<ProjectAwardDto>> = HashMap::new();
    for award in awards {
        let Some(prize) = prize_map.get(&award.prize_id) else {
            continue;
        };
        let Some(track) = track_map.get(&prize.track_id) else {
            continue;
        };
        let sponsor_name = track
            .sponsor_id
            .and_then(|sid| sponsor_map.get(&sid))
            .map(|s| s.name.clone());

        grouped
            .entry(award.project_id)
            .or_default()
            .push(ProjectAwardDto {
                award_id: award.id,
                prize_id: prize.id,
                track_id: track.id,
                track_name: track.name.clone(),
                track_kind: track.kind,
                sponsor_id: track.sponsor_id,
                sponsor_name,
                prize_name: prize.prize_name.clone(),
                prize: prize.prize.clone(),
                awarded_at: award.created_at,
            });
    }

    Ok(grouped)
}
