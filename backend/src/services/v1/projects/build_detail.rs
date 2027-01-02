//! Assembles a [`ProjectDetailDto`] from persisted `projects` and `project_sponsor_applications` rows.

use crate::dto::v1::projects::{
    DeploymentDto, GalleryImageDto, ProjectCompletionDto, ProjectDetailDto, SponsorApplicationDto,
    TechStackDto,
};
use crate::models::{project_sponsor_applications, projects};
use crate::services::v1::projects::{
    collect_submission_readiness_errors, submitted_snapshot_revision,
};

/// Builds a complete [`ProjectDetailDto`] including the computed submission readiness checklist.
pub fn build_project_detail(
    project: projects::Model,
    sponsor_apps: Vec<project_sponsor_applications::Model>,
) -> ProjectDetailDto {
    let missing_fields: Vec<String> = collect_submission_readiness_errors(&project, &sponsor_apps)
        .into_iter()
        .map(|e| e.path)
        .collect();
    let completion = ProjectCompletionDto {
        ready_to_submit: missing_fields.is_empty(),
        missing_fields,
    };

    let submitted_revision = submitted_snapshot_revision(&project);
    let has_unpublished_changes =
        submitted_revision.is_some_and(|snap_rev| project.revision > snap_rev);
    let submitted_snapshot = if submitted_revision.is_some() {
        project.submitted_snapshot.clone()
    } else {
        None
    };

    let gallery_images: Vec<GalleryImageDto> =
        serde_json::from_value(project.gallery_images).unwrap_or_default();
    let tech_stack: TechStackDto = serde_json::from_value(project.tech_stack).unwrap_or_default();
    let chains: Vec<String> = serde_json::from_value(project.chains).unwrap_or_default();
    let deployments: Vec<DeploymentDto> =
        serde_json::from_value(project.deployments).unwrap_or_default();

    let sponsor_applications = sponsor_apps
        .into_iter()
        .map(|app| SponsorApplicationDto {
            id: app.id,
            track_id: app.track_id,
            integration_explanation: app.integration_explanation,
            code_reference_urls: serde_json::from_value(app.code_reference_urls)
                .unwrap_or_default(),
            feedback_rating: app.feedback_rating,
            feedback_comment: app.feedback_comment,
        })
        .collect();

    ProjectDetailDto {
        id: project.id,
        team_id: project.team_id,
        slug: project.slug,
        status: project.status,
        revision: project.revision,
        name: project.name,
        tagline: project.tagline,
        description: project.description,
        how_its_made: project.how_its_made,
        main_track_id: project.main_track_id,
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
        completion,
        submitted_revision,
        has_unpublished_changes,
        submitted_snapshot,
        submitted_at: project.submitted_at,
        created_at: project.created_at,
        updated_at: project.updated_at,
    }
}
