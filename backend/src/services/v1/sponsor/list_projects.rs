//! Sponsor portal paginated listing service (`GET /api/v1/sponsor/projects`).

use std::collections::HashMap;

use uuid::Uuid;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::projects::TechStackDto;
use crate::dto::v1::sponsor::{
    ListSponsorProjectsQuery, ListSponsorProjectsResponse, SponsorProjectSummaryDto,
};
use crate::errors::{AppError, AppResult};
use crate::models::enums::{ProjectStatus, TrackKind};
use crate::repositories::projects::{self as projects_repo, ProjectListFilter};
use crate::repositories::teams as teams_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids,
    load_enriched_sponsor_apps_by_project_ids, load_track_summaries_by_ids,
    overlay_snapshot_sponsor_apps, reject_nul_in_project_filters,
};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Returns all `SUBMITTED` projects (immediately accessible once submitted),
/// populating `mySponsorApplications` strictly with the caller sponsor org's own applications.
pub async fn list_sponsor_projects(
    state: &AppState,
    sponsor_id: Uuid,
    query: ListSponsorProjectsQuery,
) -> AppResult<ListSponsorProjectsResponse> {
    validate_pagination(query.page, query.limit)?;
    reject_nul_in_project_filters(query.q.as_deref(), query.chain.as_deref())?;

    // Prevent cross-sponsor enumeration of competitor track applicants.
    if let Some(track_id) = query.track_id {
        let track = tracks_repo::find_track_by_id(&state.db, track_id)
            .await?
            .ok_or_else(|| AppError::Forbidden("track is not owned by your sponsor org".into()))?;
        if track.kind != TrackKind::Sponsor || track.sponsor_id != Some(sponsor_id) {
            return Err(AppError::Forbidden(
                "track is not owned by your sponsor org".into(),
            ));
        }
    }

    let filter = ProjectListFilter {
        status: Some(ProjectStatus::Submitted),
        main_track_id: query.main_track_id,
        sponsor_track_id: query.track_id,
        awarded_track_id: None,
        applied_to_sponsor_id: query.applied_to_us.map(|v| (sponsor_id, v)),
        chain: query.chain,
        has_awards: None,
        q: query.q,
        page: query.page,
        limit: query.limit,
    };

    let (rows, total) = projects_repo::list_projects(&state.db, &filter).await?;
    let rows: Vec<_> = rows.into_iter().map(apply_submitted_snapshot).collect();
    let project_ids: Vec<Uuid> = rows.iter().map(|p| p.id).collect();
    let team_ids: Vec<Uuid> = rows.iter().map(|p| p.team_id).collect();
    let main_track_ids: Vec<Uuid> = rows.iter().filter_map(|p| p.main_track_id).collect();

    let teams = teams_repo::list_teams_by_ids(&state.db, &team_ids).await?;
    let team_names: HashMap<Uuid, String> = teams.into_iter().map(|t| (t.id, t.name)).collect();

    let track_map = load_track_summaries_by_ids(&state.db, &main_track_ids).await?;
    let mut awards_map = load_awards_by_project_ids(&state.db, &project_ids).await?;
    let mut my_apps_map =
        load_enriched_sponsor_apps_by_project_ids(&state.db, &project_ids, Some(sponsor_id))
            .await?;

    let items = rows
        .into_iter()
        .map(|project| {
            let team_name = team_names
                .get(&project.team_id)
                .cloned()
                .unwrap_or_default();
            let main_track = project
                .main_track_id
                .and_then(|tid| track_map.get(&tid).cloned());
            let my_sponsor_applications = overlay_snapshot_sponsor_apps(
                &project,
                my_apps_map.remove(&project.id).unwrap_or_default(),
            );
            let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
            let tech_stack: TechStackDto =
                serde_json::from_value(project.tech_stack).unwrap_or_default();
            let applied_to_us = !my_sponsor_applications.is_empty();
            let awards = awards_map.remove(&project.id).unwrap_or_default();

            SponsorProjectSummaryDto {
                id: project.id,
                slug: project.slug,
                team_id: project.team_id,
                team_name,
                name: project.name,
                tagline: project.tagline,
                logo_url: project.logo_url,
                cover_image_url: project.cover_image_url,
                main_track,
                chains,
                tech_stack,
                applied_to_us,
                my_sponsor_applications,
                awards,
                submitted_at: project.submitted_at,
                updated_at: project.updated_at,
            }
        })
        .collect();

    Ok(ListSponsorProjectsResponse {
        items,
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
