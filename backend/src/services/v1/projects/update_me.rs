//! Multi-step partial project save with optimistic revision locking (`PATCH /api/v1/projects/me`).

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::config::AppEnv;
use crate::dto::v1::projects::{ProjectDetailDto, UpdateProjectRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use crate::models::{project_sponsor_applications, projects};
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::common::storage::delete_unreferenced_urls;
use crate::services::v1::projects::{
    build_project_detail, collect_submission_readiness_errors, normalize_deployments,
    normalize_gallery_images, normalize_sponsor_applications, normalize_tech_stack,
};
use crate::state::AppState;
use crate::utils::validation::{
    normalize_tag_list, normalize_youtube_url, validate_google_drive_url, validate_https_url,
    validate_nullable_custom_url, validate_nullable_text,
};

fn collect_project_image_urls(project: &projects::Model) -> Vec<String> {
    let mut urls = Vec::new();
    if let Some(ref url) = project.logo_url {
        urls.push(url.clone());
    }
    if let Some(ref url) = project.cover_image_url {
        urls.push(url.clone());
    }
    if let Ok(gallery) =
        serde_json::from_value::<Vec<serde_json::Value>>(project.gallery_images.clone())
    {
        for item in gallery {
            if let Some(url) = item.get("url").and_then(|v| v.as_str()) {
                urls.push(url.to_string());
            }
        }
    }
    urls
}

/// Partially updates the team's project inside the open event window with optimistic concurrency.
///
/// Works on `DRAFT` (incomplete fields allowed) and `SUBMITTED` (rolls back if a required field
/// would become invalid). Rejects `DISQUALIFIED` projects with `403 FORBIDDEN`.
pub async fn update_my_project(
    state: &AppState,
    auth: &AuthContext,
    req: UpdateProjectRequest,
) -> AppResult<ProjectDetailDto> {
    let has_update = req.name.is_some()
        || req.tagline.is_some()
        || req.description.is_some()
        || req.how_its_made.is_some()
        || req.main_track_id.is_some()
        || req.source_code_url.is_some()
        || req.live_demo_url.is_some()
        || req.pitch_deck_url.is_some()
        || req.logo_url.is_some()
        || req.cover_image_url.is_some()
        || req.gallery_images.is_some()
        || req.demo_video_url.is_some()
        || req.tech_stack.is_some()
        || req.chains.is_some()
        || req.deployments.is_some()
        || req.sponsor_applications.is_some();

    if !has_update {
        return Err(AppError::ValidationFailed {
            message: "At least one update field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide at least one project field to update".to_string(),
            }],
        });
    }

    let mut fields = Vec::new();
    let next_name = validate_nullable_text(req.name, "name", 80, &mut fields);
    let next_tagline = validate_nullable_text(req.tagline, "tagline", 140, &mut fields);
    if let Some(Some(ref t)) = next_tagline
        && t.contains(['\r', '\n'])
    {
        fields.push(FieldError {
            path: "tagline".to_string(),
            code: "single_line".to_string(),
            message: "Tagline must be a single line without newlines".to_string(),
        });
    }
    let next_description =
        validate_nullable_text(req.description, "description", 20_000, &mut fields);
    let next_how_its_made =
        validate_nullable_text(req.how_its_made, "howItsMade", 20_000, &mut fields);

    let next_source_code_url = validate_nullable_custom_url(
        req.source_code_url,
        "sourceCodeUrl",
        validate_https_url,
        &mut fields,
    );
    let next_live_demo_url = validate_nullable_custom_url(
        req.live_demo_url,
        "liveDemoUrl",
        validate_https_url,
        &mut fields,
    );
    let next_pitch_deck_url = validate_nullable_custom_url(
        req.pitch_deck_url,
        "pitchDeckUrl",
        validate_google_drive_url,
        &mut fields,
    );
    let dev_media_prefix: Option<String> = if state.config.app_env == AppEnv::Development {
        let base = state.config.s3_public_base_url.trim().trim_end_matches('/');
        if !base.is_empty() {
            Some(format!("{base}/"))
        } else {
            let ep = state.config.s3_endpoint.trim().trim_end_matches('/');
            let bucket = state.config.s3_bucket.trim();
            if !ep.is_empty() && !bucket.is_empty() {
                Some(format!("{ep}/{bucket}/"))
            } else {
                None
            }
        }
    } else {
        None
    };

    let validate_media_url = |raw: &str| -> Result<String, &'static str> {
        let trimmed = raw.trim();
        if let Some(ref prefix) = dev_media_prefix
            && trimmed.starts_with(prefix.as_str())
            && trimmed.len() > prefix.len()
            && !trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
            && trimmed.len() <= 2048
        {
            return Ok(trimmed.to_string());
        }
        validate_https_url(raw)
    };

    let next_logo_url =
        validate_nullable_custom_url(req.logo_url, "logoUrl", validate_media_url, &mut fields);
    let next_cover_image_url = validate_nullable_custom_url(
        req.cover_image_url,
        "coverImageUrl",
        validate_media_url,
        &mut fields,
    );
    let next_demo_video_url = validate_nullable_custom_url(
        req.demo_video_url,
        "demoVideoUrl",
        normalize_youtube_url,
        &mut fields,
    );

    let next_gallery = req
        .gallery_images
        .map(|items| normalize_gallery_images(items, dev_media_prefix.as_deref(), &mut fields));
    let next_tech_stack = req
        .tech_stack
        .map(|stack| normalize_tech_stack(stack, &mut fields));
    let next_chains = req
        .chains
        .map(|chains| normalize_tag_list(chains, "chains", 10, 50, &mut fields));
    let next_deployments = req
        .deployments
        .map(|deps| normalize_deployments(deps, &mut fields));
    let next_sponsor_apps = req
        .sponsor_applications
        .map(|apps| normalize_sponsor_applications(apps, &mut fields));

    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid project update payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    tracks_repo::lock_track_project_boundary(&txn, false).await?;
    let now = Utc::now().fixed_offset();
    assert_event_window_open(&txn, now).await?;

    let membership = teams_repo::find_member_by_user_id(&txn, auth.user.id)
        .await?
        .ok_or_else(|| AppError::Forbidden("join or create a team first".to_string()))?;

    let team = teams_repo::find_team_by_id_for_update(&txn, membership.team_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("join or create a team first".to_string()))?;

    // Re-verify membership after acquiring the team lock to prevent TOCTOU leave/kick races.
    let current_member = teams_repo::find_member_by_user_id(&txn, auth.user.id).await?;
    if !current_member.is_some_and(|m| m.team_id == team.id) {
        return Err(AppError::Forbidden(
            "join or create a team first".to_string(),
        ));
    }

    let existing = projects_repo::find_project_by_team_id_for_update(&txn, team.id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    if existing.status == ProjectStatus::Disqualified {
        return Err(AppError::Forbidden(
            "disqualified projects cannot be edited".to_string(),
        ));
    }
    if existing.revision != req.expected_revision {
        return Err(AppError::Conflict(
            "project revision conflict; refetch the latest draft and retry".to_string(),
        ));
    }

    // Lock all referenced tracks in sorted UUID order (`allowlist -> teams -> projects -> tracks`).
    let mut track_ids_to_lock: Vec<Uuid> = Vec::new();
    if let Some(Some(tid)) = req.main_track_id {
        track_ids_to_lock.push(tid);
    }
    if let Some(ref apps) = next_sponsor_apps {
        track_ids_to_lock.extend(apps.iter().map(|a| a.track_id));
    }
    track_ids_to_lock.sort_unstable();
    track_ids_to_lock.dedup();

    let mut locked_tracks = HashMap::with_capacity(track_ids_to_lock.len());
    for tid in track_ids_to_lock {
        if let Some(track) = tracks_repo::find_track_by_id_for_update(&txn, tid).await? {
            locked_tracks.insert(tid, track);
        }
    }

    if let Some(Some(tid)) = req.main_track_id {
        let track = locked_tracks
            .get(&tid)
            .ok_or_else(|| AppError::NotFound("main track not found".to_string()))?;
        if track.kind != TrackKind::Main {
            return Err(AppError::ValidationFailed {
                message: "Invalid main track".to_string(),
                fields: vec![FieldError {
                    path: "mainTrackId".to_string(),
                    code: "wrong_track_kind".to_string(),
                    message: "mainTrackId must reference a MAIN track".to_string(),
                }],
            });
        }
    }

    if let Some(ref apps) = next_sponsor_apps {
        for (idx, app) in apps.iter().enumerate() {
            let track = locked_tracks
                .get(&app.track_id)
                .ok_or_else(|| AppError::NotFound("sponsor track not found".to_string()))?;
            if track.kind != TrackKind::Sponsor {
                return Err(AppError::ValidationFailed {
                    message: "Invalid sponsor track application".to_string(),
                    fields: vec![FieldError {
                        path: format!("sponsorApplications[{idx}].trackId"),
                        code: "wrong_track_kind".to_string(),
                        message: "Sponsor application trackId must reference a SPONSOR track"
                            .to_string(),
                    }],
                });
            }
        }
    }

    let next_revision = existing
        .revision
        .checked_add(1)
        .ok_or_else(|| AppError::Conflict("project revision exhausted".to_string()))?;
    let project_id = existing.id;
    let old_media_urls = collect_project_image_urls(&existing);

    let mut changed_fields: Vec<&'static str> = Vec::new();
    let mut active: projects::ActiveModel = existing.into();

    macro_rules! set_field {
        ($opt:expr, $col:ident, $label:expr) => {
            if let Some(val) = $opt {
                active.$col = Set(val);
                changed_fields.push($label);
            }
        };
    }

    set_field!(next_name, name, "name");
    set_field!(next_tagline, tagline, "tagline");
    set_field!(next_description, description, "description");
    set_field!(next_how_its_made, how_its_made, "howItsMade");
    set_field!(req.main_track_id, main_track_id, "mainTrackId");
    set_field!(next_source_code_url, source_code_url, "sourceCodeUrl");
    set_field!(next_live_demo_url, live_demo_url, "liveDemoUrl");
    set_field!(next_pitch_deck_url, pitch_deck_url, "pitchDeckUrl");
    set_field!(next_logo_url, logo_url, "logoUrl");
    set_field!(next_cover_image_url, cover_image_url, "coverImageUrl");
    set_field!(next_demo_video_url, demo_video_url, "demoVideoUrl");

    if let Some(gallery) = next_gallery {
        active.gallery_images = Set(serde_json::to_value(gallery)
            .map_err(|e| AppError::Internal(format!("failed to serialize gallery: {e}")))?);
        changed_fields.push("galleryImages");
    }
    if let Some(stack) = next_tech_stack {
        active.tech_stack = Set(serde_json::to_value(stack)
            .map_err(|e| AppError::Internal(format!("failed to serialize tech stack: {e}")))?);
        changed_fields.push("techStack");
    }
    if let Some(chains) = next_chains {
        active.chains = Set(serde_json::to_value(chains)
            .map_err(|e| AppError::Internal(format!("failed to serialize chains: {e}")))?);
        changed_fields.push("chains");
    }
    if let Some(deployments) = next_deployments {
        active.deployments = Set(serde_json::to_value(deployments)
            .map_err(|e| AppError::Internal(format!("failed to serialize deployments: {e}")))?);
        changed_fields.push("deployments");
    }

    active.revision = Set(next_revision);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = projects_repo::update_project(&txn, active).await?;

    let final_apps = if let Some(apps) = next_sponsor_apps {
        changed_fields.push("sponsorApplications");
        let existing_rows =
            projects_repo::list_project_sponsor_applications(&txn, project_id).await?;
        let mut existing_by_track: HashMap<Uuid, project_sponsor_applications::Model> =
            existing_rows
                .into_iter()
                .map(|row| (row.track_id, row))
                .collect();
        let incoming_tracks: HashSet<Uuid> = apps.iter().map(|a| a.track_id).collect();

        // Remove sponsor applications dropped in this update.
        for (track_id, old_row) in &existing_by_track {
            if !incoming_tracks.contains(track_id) {
                projects_repo::delete_project_sponsor_application_by_id(&txn, old_row.id).await?;
            }
        }

        // Upsert by (project_id, track_id) to preserve row IDs and creation audit metadata.
        let mut saved = Vec::with_capacity(apps.len());
        for app in apps {
            let urls_json = serde_json::to_value(&app.code_reference_urls)
                .map_err(|e| AppError::Internal(format!("failed to serialize code URLs: {e}")))?;
            if let Some(old_row) = existing_by_track.remove(&app.track_id) {
                let mut active_app: project_sponsor_applications::ActiveModel = old_row.into();
                active_app.integration_explanation = Set(app.integration_explanation);
                active_app.code_reference_urls = Set(urls_json);
                active_app.feedback_rating = Set(app.feedback_rating);
                active_app.feedback_comment = Set(app.feedback_comment);
                active_app.updated_at = Set(now);
                active_app.updated_by = Set(Some(auth.user.id));
                let row =
                    projects_repo::update_project_sponsor_application(&txn, active_app).await?;
                saved.push(row);
            } else {
                let row = projects_repo::insert_project_sponsor_application(
                    &txn,
                    project_sponsor_applications::ActiveModel {
                        id: Set(Uuid::new_v4()),
                        project_id: Set(project_id),
                        track_id: Set(app.track_id),
                        integration_explanation: Set(app.integration_explanation),
                        code_reference_urls: Set(urls_json),
                        feedback_rating: Set(app.feedback_rating),
                        feedback_comment: Set(app.feedback_comment),
                        created_at: Set(now),
                        created_by: Set(auth.user.id),
                        updated_at: Set(now),
                        updated_by: Set(None),
                    },
                )
                .await?;
                saved.push(row);
            }
        }
        saved
    } else {
        projects_repo::list_project_sponsor_applications(&txn, project_id).await?
    };

    // Submitted projects must remain valid across edits (returning Err rolls back the transaction).
    if updated.status == ProjectStatus::Submitted {
        let missing = collect_submission_readiness_errors(&updated, &final_apps);
        if !missing.is_empty() {
            return Err(AppError::ValidationFailed {
                message: "Submitted project must keep all required fields valid".to_string(),
                fields: missing,
            });
        }
    }

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_UPDATED",
        "projects",
        Some(updated.id),
        None,
        json!({
            "teamId": updated.team_id,
            "revision": updated.revision,
            "changedFields": changed_fields,
        }),
    )
    .await?;

    txn.commit().await?;

    if !old_media_urls.is_empty() {
        let keep_owned = collect_project_image_urls(&updated);
        let keep_refs: Vec<Option<&str>> = keep_owned.iter().map(|s| Some(s.as_str())).collect();
        delete_unreferenced_urls(state, old_media_urls, &keep_refs).await;
    }

    Ok(build_project_detail(updated, final_apps))
}
