//! Sponsor portal single project detail service (`GET /api/v1/sponsor/projects/{project_id}`).

use uuid::Uuid;

use crate::dto::v1::projects::{DeploymentDto, GalleryImageDto, TechStackDto};
use crate::dto::v1::sponsor::SponsorProjectDetailDto;
use crate::errors::{AppError, AppResult};
use crate::models::enums::ProjectStatus;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids,
    load_enriched_sponsor_apps_by_project_ids, load_snapshot_enriched_sponsor_apps,
    load_track_summaries_by_ids, map_public_team_members,
};
use crate::state::AppState;

/// Fetches full detail for a `SUBMITTED` project for an authenticated `SPONSOR`.
///
/// Team member emails and other sponsors' applications/feedback are never returned.
pub async fn get_sponsor_project(
    state: &AppState,
    sponsor_id: Uuid,
    project_id: Uuid,
) -> AppResult<SponsorProjectDetailDto> {
    let project = projects_repo::find_project_by_id(&state.db, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    if project.status != ProjectStatus::Submitted {
        return Err(AppError::NotFound("project not found".to_string()));
    }
    let project = apply_submitted_snapshot(project);

    let team = teams_repo::find_team_by_id(&state.db, project.team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;
    let member_pairs = teams_repo::list_team_members_with_users(&state.db, &[team.id]).await?;
    let members = map_public_team_members(team.leader_id, member_pairs);

    let main_track = if let Some(tid) = project.main_track_id {
        load_track_summaries_by_ids(&state.db, &[tid])
            .await?
            .remove(&tid)
    } else {
        None
    };

    let my_sponsor_applications =
        match load_snapshot_enriched_sponsor_apps(&state.db, &project, Some(sponsor_id)).await? {
            Some(apps) => apps,
            None => load_enriched_sponsor_apps_by_project_ids(
                &state.db,
                &[project.id],
                Some(sponsor_id),
            )
            .await?
            .remove(&project.id)
            .unwrap_or_default(),
        };
    let applied_to_us = !my_sponsor_applications.is_empty();

    let awards = load_awards_by_project_ids(&state.db, &[project.id])
        .await?
        .remove(&project.id)
        .unwrap_or_default();

    let gallery_images: Vec<GalleryImageDto> =
        serde_json::from_value(project.gallery_images).unwrap_or_default();
    let tech_stack: TechStackDto = serde_json::from_value(project.tech_stack).unwrap_or_default();
    let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
    let deployments: Vec<DeploymentDto> =
        serde_json::from_value(project.deployments).unwrap_or_default();

    Ok(SponsorProjectDetailDto {
        id: project.id,
        slug: project.slug,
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
        applied_to_us,
        my_sponsor_applications,
        awards,
        submitted_at: project.submitted_at,
        created_at: project.created_at,
        updated_at: project.updated_at,
    })
}
