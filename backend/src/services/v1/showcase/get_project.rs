//! Public showcase single project lookup by slug (`GET /api/v1/showcase/projects/{slug}`).

use chrono::Utc;

use crate::dto::v1::projects::{DeploymentDto, GalleryImageDto, TechStackDto};
use crate::dto::v1::showcase::ShowcaseProjectDetailDto;
use crate::errors::{AppError, AppResult};
use crate::models::enums::ProjectStatus;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::event::assert_showcase_open;
use crate::services::v1::projects::{
    apply_submitted_snapshot, load_awards_by_project_ids, load_track_summaries_by_ids,
    map_public_team_members,
};
use crate::state::AppState;

const MAX_SLUG_LEN: usize = 120;

/// Returns the public-safe detail view of a `SUBMITTED` project by slug once showcase is open.
///
/// Omits all private sponsor applications/feedback, member emails, join codes,
/// disqualification reasons, and audit actor UUIDs.
pub async fn get_showcase_project_by_slug(
    state: &AppState,
    slug: String,
) -> AppResult<ShowcaseProjectDetailDto> {
    assert_showcase_open(&state.db, Utc::now().fixed_offset()).await?;

    let trimmed = slug.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_SLUG_LEN || trimmed.contains('\0') {
        return Err(AppError::NotFound("project not found".to_string()));
    }

    let project = projects_repo::find_project_by_slug(&state.db, trimmed)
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

    Ok(ShowcaseProjectDetailDto {
        id: project.id,
        slug: project.slug,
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
        awards,
        submitted_at: project.submitted_at,
    })
}
