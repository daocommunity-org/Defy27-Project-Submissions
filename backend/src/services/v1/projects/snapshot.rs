//! Helpers for building and applying immutable published `submitted_snapshot` copies.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::dto::v1::projects::{EnrichedSponsorApplicationDto, SponsorApplicationDto};
use crate::models::enums::ProjectStatus;
use crate::models::{project_sponsor_applications, projects};

/// Serializable snapshot of a validated, submitted project read by judges, sponsors, and showcase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmittedProjectSnapshot {
    /// Working revision that produced this submitted snapshot.
    pub submitted_revision: i32,
    /// Project name at submission time.
    pub name: Option<String>,
    /// Project slug at submission time.
    pub slug: String,
    /// Short tagline at submission time.
    pub tagline: Option<String>,
    /// Markdown description at submission time.
    pub description: Option<String>,
    /// Markdown build story at submission time.
    pub how_its_made: Option<String>,
    /// Selected `MAIN` track UUID at submission time.
    pub main_track_id: Option<Uuid>,
    /// Source repository URL at submission time.
    pub source_code_url: Option<String>,
    /// Live demo URL at submission time.
    pub live_demo_url: Option<String>,
    /// Optional pitch deck URL at submission time.
    pub pitch_deck_url: Option<String>,
    /// Logo URL at submission time.
    pub logo_url: Option<String>,
    /// Cover image URL at submission time.
    pub cover_image_url: Option<String>,
    /// Gallery screenshots JSON array at submission time.
    pub gallery_images: Json,
    /// Normalized YouTube demo video URL at submission time.
    pub demo_video_url: Option<String>,
    /// Tech stack JSON object at submission time.
    pub tech_stack: Json,
    /// Target chains JSON array at submission time.
    pub chains: Json,
    /// Smart contract deployments JSON array at submission time.
    pub deployments: Json,
    /// Sponsor track applications captured at submission time.
    #[serde(default)]
    pub sponsor_applications: Vec<SponsorApplicationDto>,
}

/// Captures the current project row and its sponsor applications into a JSON snapshot.
pub fn build_submitted_snapshot(
    project: &projects::Model,
    sponsor_apps: &[project_sponsor_applications::Model],
) -> Json {
    let snap = SubmittedProjectSnapshot {
        submitted_revision: project.revision,
        name: project.name.clone(),
        slug: project.slug.clone(),
        tagline: project.tagline.clone(),
        description: project.description.clone(),
        how_its_made: project.how_its_made.clone(),
        main_track_id: project.main_track_id,
        source_code_url: project.source_code_url.clone(),
        live_demo_url: project.live_demo_url.clone(),
        pitch_deck_url: project.pitch_deck_url.clone(),
        logo_url: project.logo_url.clone(),
        cover_image_url: project.cover_image_url.clone(),
        gallery_images: project.gallery_images.clone(),
        demo_video_url: project.demo_video_url.clone(),
        tech_stack: project.tech_stack.clone(),
        chains: project.chains.clone(),
        deployments: project.deployments.clone(),
        sponsor_applications: sponsor_apps
            .iter()
            .map(|app| SponsorApplicationDto {
                id: app.id,
                track_id: app.track_id,
                integration_explanation: app.integration_explanation.clone(),
                code_reference_urls: serde_json::from_value(app.code_reference_urls.clone())
                    .unwrap_or_default(),
                feedback_rating: app.feedback_rating,
                feedback_comment: app.feedback_comment.clone(),
            })
            .collect(),
    };
    serde_json::to_value(snap).unwrap_or(Json::Null)
}

/// Extracts the parsed [`SubmittedProjectSnapshot`] from a project row if present and valid.
pub fn parse_submitted_snapshot(project: &projects::Model) -> Option<SubmittedProjectSnapshot> {
    if project.status != ProjectStatus::Submitted {
        return None;
    }
    let raw = project.submitted_snapshot.as_ref()?;
    serde_json::from_value(raw.clone()).ok()
}

/// Returns the revision captured inside `submitted_snapshot`, if any.
pub fn submitted_snapshot_revision(project: &projects::Model) -> Option<i32> {
    parse_submitted_snapshot(project).map(|s| s.submitted_revision)
}

/// Overlays `submitted_snapshot` fields onto `project` for judge, sponsor, and showcase views.
///
/// Leaves `DRAFT`/`DISQUALIFIED` projects (or rows without a snapshot) unchanged.
pub fn apply_submitted_snapshot(mut project: projects::Model) -> projects::Model {
    let Some(snap) = parse_submitted_snapshot(&project) else {
        return project;
    };
    project.name = snap.name;
    project.slug = snap.slug;
    project.tagline = snap.tagline;
    project.description = snap.description;
    project.how_its_made = snap.how_its_made;
    project.main_track_id = snap.main_track_id;
    project.source_code_url = snap.source_code_url;
    project.live_demo_url = snap.live_demo_url;
    project.pitch_deck_url = snap.pitch_deck_url;
    project.logo_url = snap.logo_url;
    project.cover_image_url = snap.cover_image_url;
    project.gallery_images = snap.gallery_images;
    project.demo_video_url = snap.demo_video_url;
    project.tech_stack = snap.tech_stack;
    project.chains = snap.chains;
    project.deployments = snap.deployments;
    project
}

/// Overlays sponsor application fields from `submitted_snapshot` onto hydrated enriched apps.
///
/// Keeps track/sponsor metadata from `enriched` while restoring the submitted explanation,
/// code reference URLs, rating, and feedback comment so judges never see unpublished edits.
pub fn overlay_snapshot_sponsor_apps(
    project: &projects::Model,
    enriched: Vec<EnrichedSponsorApplicationDto>,
) -> Vec<EnrichedSponsorApplicationDto> {
    let Some(snap) = parse_submitted_snapshot(project) else {
        return enriched;
    };
    let snap_by_track: HashMap<Uuid, SponsorApplicationDto> = snap
        .sponsor_applications
        .into_iter()
        .map(|app| (app.track_id, app))
        .collect();
    enriched
        .into_iter()
        .filter_map(|mut app| {
            let snap_app = snap_by_track.get(&app.track_id)?;
            app.integration_explanation = snap_app.integration_explanation.clone();
            app.code_reference_urls = snap_app.code_reference_urls.clone();
            app.feedback_rating = snap_app.feedback_rating;
            app.feedback_comment = snap_app.feedback_comment.clone();
            Some(app)
        })
        .collect()
}
