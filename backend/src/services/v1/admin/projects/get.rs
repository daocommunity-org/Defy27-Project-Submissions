//! Administrative/OC single project detail service (`GET /api/v1/admin/projects/{project_id}`).

use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AdminProjectDetailDto;
use crate::dto::v1::projects::{
    DeploymentDto, GalleryImageDto, ProjectCompletionDto, TechStackDto,
};
use crate::errors::{AppError, AppResult};
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, collect_submission_readiness_errors, load_awards_by_project_ids,
    load_enriched_sponsor_apps_by_project_ids, load_snapshot_enriched_sponsor_apps,
    load_track_summaries_by_ids, parse_submitted_snapshot,
};
use crate::services::v1::teams::map_team_members;
use crate::state::AppState;

/// Returns full unrestricted details for any project (team member emails, all sponsor apps, awards, audit metadata).
pub async fn get_admin_project(
    state: &AppState,
    project_id: Uuid,
) -> AppResult<AdminProjectDetailDto> {
    get_admin_project_with_conn(&state.db, project_id).await
}

/// Fetches full unrestricted project details using an existing connection or transaction.
pub async fn get_admin_project_with_conn<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
) -> AppResult<AdminProjectDetailDto> {
    let project = projects_repo::find_project_by_id(db, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;
    let project = apply_submitted_snapshot(project);

    let team = teams_repo::find_team_by_id(db, project.team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;
    let member_pairs = teams_repo::list_team_members_with_users(db, &[team.id]).await?;
    let members = map_team_members(team.leader_id, member_pairs);

    let main_track = if let Some(tid) = project.main_track_id {
        load_track_summaries_by_ids(db, &[tid]).await?.remove(&tid)
    } else {
        None
    };

    let raw_apps = projects_repo::list_sponsor_apps_by_project_ids(db, &[project.id], None).await?;
    let missing_fields: Vec<String> = if parse_submitted_snapshot(&project).is_some() {
        Vec::new()
    } else {
        collect_submission_readiness_errors(&project, &raw_apps)
            .into_iter()
            .map(|e| e.path)
            .collect()
    };
    let completion = ProjectCompletionDto {
        ready_to_submit: missing_fields.is_empty(),
        missing_fields,
    };

    let sponsor_applications = match load_snapshot_enriched_sponsor_apps(db, &project, None).await?
    {
        Some(apps) => apps,
        None => load_enriched_sponsor_apps_by_project_ids(db, &[project.id], None)
            .await?
            .remove(&project.id)
            .unwrap_or_default(),
    };

    let awards = load_awards_by_project_ids(db, &[project.id])
        .await?
        .remove(&project.id)
        .unwrap_or_default();

    let gallery_images: Vec<GalleryImageDto> =
        serde_json::from_value(project.gallery_images).unwrap_or_default();
    let tech_stack: TechStackDto = serde_json::from_value(project.tech_stack).unwrap_or_default();
    let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
    let deployments: Vec<DeploymentDto> =
        serde_json::from_value(project.deployments).unwrap_or_default();

    Ok(AdminProjectDetailDto {
        id: project.id,
        slug: project.slug,
        status: project.status,
        revision: project.revision,
        team_id: team.id,
        team_name: team.name,
        members,
        name: project.name,
        tagline: project.tagline,
        description: project.description,
        how_its_made: project.how_its_made,
        main_track,
        source_code_url: project.source_code_url,
        live_demo_url: project.live_demo_url,
        pitch_deck_url: project.pitch_deck_url,
        logo_url: project.logo_url,
        cover_image_url: project.cover_image_url,
        gallery_images,
        demo_video_url: project.demo_video_url,
        tech_stack,
        chains,
        deployments,
        sponsor_applications,
        awards,
        completion,
        disqualified_at: project.disqualified_at,
        disqualification_reason: project.disqualification_reason,
        submitted_at: project.submitted_at,
        created_at: project.created_at,
        created_by: project.created_by,
        updated_at: project.updated_at,
        updated_by: project.updated_by,
    })
}
