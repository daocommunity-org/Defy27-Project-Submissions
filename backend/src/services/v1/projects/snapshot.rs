//! Helpers for building and applying immutable published `submitted_snapshot` copies.

use std::collections::HashMap;

use sea_orm::ConnectionTrait;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::dto::v1::projects::{EnrichedSponsorApplicationDto, SponsorApplicationDto};
use crate::errors::AppResult;
use crate::models::enums::ProjectStatus;
use crate::models::{project_sponsor_applications, projects, sponsors, tracks};
use crate::repositories::tracks as tracks_repo;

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

/// Collects all media URLs (`logo_url`, `cover_image_url`, and `gallery_images[].url`)
/// from both the working copy and `submitted_snapshot` (if present).
pub fn collect_all_project_media_urls(project: &projects::Model) -> Vec<String> {
    let mut urls = Vec::new();
    let push_gallery = |value: &Json, out: &mut Vec<String>| {
        if let Some(items) = value.as_array() {
            for item in items {
                if let Some(url) = item.get("url").and_then(Json::as_str) {
                    out.push(url.to_string());
                }
            }
        }
    };
    if let Some(ref url) = project.logo_url {
        urls.push(url.clone());
    }
    if let Some(ref url) = project.cover_image_url {
        urls.push(url.clone());
    }
    push_gallery(&project.gallery_images, &mut urls);

    if let Some(snap) = project.submitted_snapshot.as_ref() {
        if let Some(url) = snap.get("logoUrl").and_then(Json::as_str) {
            urls.push(url.to_string());
        }
        if let Some(url) = snap.get("coverImageUrl").and_then(Json::as_str) {
            urls.push(url.to_string());
        }
        if let Some(gallery) = snap.get("galleryImages") {
            push_gallery(gallery, &mut urls);
        }
    }
    urls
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

/// Hydrates sponsor applications directly from `project.submitted_snapshot` so applications
/// dropped from the team's working copy remain visible to sponsors and admins until resubmission.
///
/// Returns `Ok(None)` when the project has no valid `SUBMITTED` snapshot.
pub async fn load_snapshot_enriched_sponsor_apps<C: ConnectionTrait>(
    db: &C,
    project: &projects::Model,
    sponsor_id_scope: Option<Uuid>,
) -> AppResult<Option<Vec<EnrichedSponsorApplicationDto>>> {
    let Some(snap) = parse_submitted_snapshot(project) else {
        return Ok(None);
    };
    if snap.sponsor_applications.is_empty() {
        return Ok(Some(Vec::new()));
    }

    let track_ids: Vec<Uuid> = snap
        .sponsor_applications
        .iter()
        .map(|a| a.track_id)
        .collect();
    let track_rows = tracks_repo::list_tracks_by_ids(db, &track_ids).await?;
    let track_map: HashMap<Uuid, tracks::Model> =
        track_rows.into_iter().map(|t| (t.id, t)).collect();

    let sponsor_ids: Vec<Uuid> = track_map.values().filter_map(|t| t.sponsor_id).collect();
    let sponsor_rows = tracks_repo::list_sponsors_by_ids(db, &sponsor_ids).await?;
    let sponsor_map: HashMap<Uuid, sponsors::Model> =
        sponsor_rows.into_iter().map(|s| (s.id, s)).collect();

    let out = snap
        .sponsor_applications
        .into_iter()
        .filter_map(|app| {
            let track = track_map.get(&app.track_id)?;
            if let Some(scope_id) = sponsor_id_scope
                && track.sponsor_id != Some(scope_id)
            {
                return None;
            }
            let sponsor_name = track
                .sponsor_id
                .and_then(|sid| sponsor_map.get(&sid))
                .map(|s| s.name.clone());
            Some(EnrichedSponsorApplicationDto {
                id: app.id,
                track_id: app.track_id,
                track_name: track.name.clone(),
                sponsor_id: track.sponsor_id,
                sponsor_name,
                integration_explanation: app.integration_explanation,
                code_reference_urls: app.code_reference_urls,
                feedback_rating: app.feedback_rating,
                feedback_comment: app.feedback_comment,
            })
        })
        .collect();

    Ok(Some(out))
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
