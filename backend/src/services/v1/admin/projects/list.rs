//! Administrative/OC paginated listing service for all projects (`GET /api/v1/admin/projects`).

use std::collections::HashMap;

use uuid::Uuid;

use crate::dto::v1::admin::projects::{
    AdminProjectSummaryDto, ListAdminProjectsQuery, ListAdminProjectsResponse,
};
use crate::dto::v1::common::PaginationDto;
use crate::errors::AppResult;
use crate::repositories::projects::{self as projects_repo, ProjectListFilter};
use crate::repositories::teams as teams_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids, load_track_summaries_by_ids,
    parse_submitted_snapshot, reject_nul_in_project_filters,
};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Lists all projects across all statuses (`DRAFT`, `SUBMITTED`, `DISQUALIFIED`) for `OC` and root `ADMIN`.
pub async fn list_admin_projects(
    state: &AppState,
    query: ListAdminProjectsQuery,
) -> AppResult<ListAdminProjectsResponse> {
    validate_pagination(query.page, query.limit)?;
    reject_nul_in_project_filters(query.q.as_deref(), query.chain.as_deref())?;

    let filter = ProjectListFilter {
        status: query.status,
        main_track_id: query.main_track_id,
        sponsor_track_id: query.sponsor_track_id,
        awarded_track_id: None,
        applied_to_sponsor_id: None,
        chain: query.chain,
        has_awards: query.has_awards,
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

    let member_counts = teams_repo::count_members_by_team_ids(&state.db, &team_ids).await?;
    let sponsor_app_counts =
        projects_repo::count_sponsor_apps_by_project_ids(&state.db, &project_ids).await?;

    let track_map = load_track_summaries_by_ids(&state.db, &main_track_ids).await?;
    let mut awards_map = load_awards_by_project_ids(&state.db, &project_ids).await?;

    let items = rows
        .into_iter()
        .map(|project| {
            let team_name = team_names
                .get(&project.team_id)
                .cloned()
                .unwrap_or_default();
            let member_count = member_counts.get(&project.team_id).copied().unwrap_or(0);
            let main_track = project
                .main_track_id
                .and_then(|tid| track_map.get(&tid).cloned());
            let sponsor_application_count = parse_submitted_snapshot(&project)
                .map(|snap| snap.sponsor_applications.len() as u64)
                .unwrap_or_else(|| sponsor_app_counts.get(&project.id).copied().unwrap_or(0));
            let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
            let awards = awards_map.remove(&project.id).unwrap_or_default();

            AdminProjectSummaryDto {
                id: project.id,
                slug: project.slug,
                status: project.status,
                revision: project.revision,
                team_id: project.team_id,
                team_name,
                member_count,
                name: project.name,
                tagline: project.tagline,
                logo_url: project.logo_url,
                main_track,
                chains,
                sponsor_application_count,
                awards,
                disqualified_at: project.disqualified_at,
                disqualification_reason: project.disqualification_reason,
                submitted_at: project.submitted_at,
                created_at: project.created_at,
                updated_at: project.updated_at,
            }
        })
        .collect();

    Ok(ListAdminProjectsResponse {
        items,
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
