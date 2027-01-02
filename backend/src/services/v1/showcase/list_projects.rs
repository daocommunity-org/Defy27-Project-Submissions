//! Public showcase paginated listing service (`GET /api/v1/showcase/projects`).

use std::collections::HashMap;

use chrono::Utc;
use uuid::Uuid;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::projects::TechStackDto;
use crate::dto::v1::showcase::{
    ListShowcaseProjectsQuery, ListShowcaseProjectsResponse, ShowcaseProjectSummaryDto,
};
use crate::errors::AppResult;
use crate::models::enums::ProjectStatus;
use crate::repositories::projects::{self as projects_repo, ProjectListFilter};
use crate::repositories::teams as teams_repo;
use crate::services::common::event::assert_showcase_open;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids, load_track_summaries_by_ids,
    reject_nul_in_project_filters,
};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Lists `SUBMITTED` projects for the public showcase once `now >= showcase_release_at`.
///
/// Never exposes `DRAFT`/`DISQUALIFIED` projects, member emails, or private sponsor feedback.
pub async fn list_showcase_projects(
    state: &AppState,
    query: ListShowcaseProjectsQuery,
) -> AppResult<ListShowcaseProjectsResponse> {
    assert_showcase_open(&state.db, Utc::now().fixed_offset()).await?;
    validate_pagination(query.page, query.limit)?;
    reject_nul_in_project_filters(query.q.as_deref(), query.chain.as_deref())?;

    let filter = ProjectListFilter {
        status: Some(ProjectStatus::Submitted),
        main_track_id: query.main_track_id,
        sponsor_track_id: None,
        awarded_track_id: query.sponsor_track_id,
        applied_to_sponsor_id: None,
        chain: query.chain,
        has_awards: if query.winners_only == Some(true) {
            Some(true)
        } else {
            None
        },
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
            let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
            let tech_stack: TechStackDto =
                serde_json::from_value(project.tech_stack).unwrap_or_default();
            let awards = awards_map.remove(&project.id).unwrap_or_default();

            ShowcaseProjectSummaryDto {
                id: project.id,
                slug: project.slug,
                team_name,
                name: project.name,
                tagline: project.tagline,
                logo_url: project.logo_url,
                cover_image_url: project.cover_image_url,
                main_track,
                chains,
                tech_stack,
                awards,
                submitted_at: project.submitted_at,
            }
        })
        .collect();

    Ok(ListShowcaseProjectsResponse {
        items,
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
