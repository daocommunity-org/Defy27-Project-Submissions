//! Batch loader resolving `project_sponsor_applications` into [`EnrichedSponsorApplicationDto`].

use std::collections::{HashMap, HashSet};

use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::dto::v1::projects::EnrichedSponsorApplicationDto;
use crate::errors::AppResult;
use crate::models::{sponsors, tracks};
use crate::repositories::projects as projects_repo;
use crate::repositories::tracks as tracks_repo;

/// Loads sponsor applications grouped by `project_id`.
///
/// When `sponsor_id_scope` is `Some(sid)`, filters in SQL so only applications
/// targeting tracks owned by `sid` are ever fetched or returned.
pub async fn load_enriched_sponsor_apps_by_project_ids<C: ConnectionTrait>(
    db: &C,
    project_ids: &[Uuid],
    sponsor_id_scope: Option<Uuid>,
) -> AppResult<HashMap<Uuid, Vec<EnrichedSponsorApplicationDto>>> {
    if project_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let apps =
        projects_repo::list_sponsor_apps_by_project_ids(db, project_ids, sponsor_id_scope).await?;
    if apps.is_empty() {
        return Ok(HashMap::new());
    }

    let track_ids: Vec<Uuid> = apps
        .iter()
        .map(|a| a.track_id)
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

    let mut grouped: HashMap<Uuid, Vec<EnrichedSponsorApplicationDto>> = HashMap::new();
    for app in apps {
        let Some(track) = track_map.get(&app.track_id) else {
            continue;
        };
        let sponsor_name = track
            .sponsor_id
            .and_then(|sid| sponsor_map.get(&sid))
            .map(|s| s.name.clone());
        let code_reference_urls: Vec<String> =
            serde_json::from_value(app.code_reference_urls).unwrap_or_default();

        grouped
            .entry(app.project_id)
            .or_default()
            .push(EnrichedSponsorApplicationDto {
                id: app.id,
                track_id: app.track_id,
                track_name: track.name.clone(),
                sponsor_id: track.sponsor_id,
                sponsor_name,
                integration_explanation: app.integration_explanation,
                code_reference_urls,
                feedback_rating: app.feedback_rating,
                feedback_comment: app.feedback_comment,
            });
    }

    Ok(grouped)
}
