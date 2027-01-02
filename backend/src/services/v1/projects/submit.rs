//! Submits or resubmits the team’s saved project (`POST /api/v1/projects/me/submit`).

use std::collections::HashMap;

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::projects::{ProjectDetailDto, SubmitProjectRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use crate::models::projects;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::common::storage::delete_unreferenced_urls;
use crate::services::v1::projects::{
    build_project_detail, build_submitted_snapshot, collect_all_project_media_urls,
    collect_submission_readiness_errors,
};
use crate::state::AppState;

/// Validates team size and all required fields across Steps 1–5, then records the submitted revision.
pub async fn submit_my_project(
    state: &AppState,
    auth: &AuthContext,
    req: SubmitProjectRequest,
) -> AppResult<ProjectDetailDto> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    tracks_repo::lock_track_project_boundary(&txn, false).await?;
    let now = Utc::now().fixed_offset();
    let settings = assert_event_window_open(&txn, now).await?;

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
            "disqualified projects cannot be submitted".to_string(),
        ));
    }
    if existing.revision != req.expected_revision {
        return Err(AppError::Conflict(
            "project revision conflict; refetch the latest draft and retry".to_string(),
        ));
    }

    let member_count = teams_repo::count_team_members(&txn, team.id).await?;
    let min_sz = u64::try_from(settings.min_team_size).unwrap_or(1);
    let max_sz = u64::try_from(settings.max_team_size).unwrap_or(u64::MAX);
    if member_count < min_sz || member_count > max_sz {
        return Err(AppError::ValidationFailed {
            message: "Team size does not meet event requirements".to_string(),
            fields: vec![FieldError {
                path: "teamSize".to_string(),
                code: "range".to_string(),
                message: format!(
                    "Team must have between {} and {} members to submit",
                    settings.min_team_size, settings.max_team_size
                ),
            }],
        });
    }

    let apps = projects_repo::list_project_sponsor_applications(&txn, existing.id).await?;
    let mut errors = collect_submission_readiness_errors(&existing, &apps);

    // Lock referenced tracks in sorted UUID order (`allowlist -> teams -> projects -> tracks`).
    let mut track_ids_to_lock: Vec<Uuid> = apps.iter().map(|a| a.track_id).collect();
    if let Some(tid) = existing.main_track_id {
        track_ids_to_lock.push(tid);
    }
    track_ids_to_lock.sort_unstable();
    track_ids_to_lock.dedup();

    let mut locked_tracks = HashMap::with_capacity(track_ids_to_lock.len());
    for tid in track_ids_to_lock {
        if let Some(track) = tracks_repo::find_track_by_id_for_update(&txn, tid).await? {
            locked_tracks.insert(tid, track);
        }
    }

    if let Some(tid) = existing.main_track_id {
        match locked_tracks.get(&tid) {
            Some(t) if t.kind == TrackKind::Main => {}
            _ => errors.push(FieldError {
                path: "mainTrackId".to_string(),
                code: "invalid_track".to_string(),
                message: "Selected main track no longer exists or is invalid".to_string(),
            }),
        }
    }
    for (idx, app) in apps.iter().enumerate() {
        match locked_tracks.get(&app.track_id) {
            Some(t) if t.kind == TrackKind::Sponsor => {}
            _ => errors.push(FieldError {
                path: format!("sponsorApplications[{idx}].trackId"),
                code: "invalid_track".to_string(),
                message: "Selected sponsor track no longer exists or is invalid".to_string(),
            }),
        }
    }

    if !errors.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Project is incomplete and cannot be submitted yet".to_string(),
            fields: errors,
        });
    }

    let old_media_urls = collect_all_project_media_urls(&existing);
    let next_revision = existing
        .revision
        .checked_add(1)
        .ok_or_else(|| AppError::Conflict("project revision exhausted".to_string()))?;
    let mut snapshot_source = existing.clone();
    snapshot_source.revision = next_revision;
    snapshot_source.status = ProjectStatus::Submitted;
    let snapshot = build_submitted_snapshot(&snapshot_source, &apps);

    let mut active: projects::ActiveModel = existing.into();
    active.status = Set(ProjectStatus::Submitted);
    active.submitted_snapshot = Set(Some(snapshot));
    if active.submitted_at.as_ref().is_none() {
        active.submitted_at = Set(Some(now));
    }
    active.revision = Set(next_revision);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let submitted = projects_repo::update_project(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_SUBMITTED",
        "projects",
        Some(submitted.id),
        None,
        json!({
            "teamId": submitted.team_id,
            "revision": submitted.revision,
            "sponsorApplicationCount": apps.len(),
        }),
    )
    .await?;

    txn.commit().await?;
    if !old_media_urls.is_empty() {
        let keep_owned = collect_all_project_media_urls(&submitted);
        let keep_refs: Vec<Option<&str>> = keep_owned.iter().map(|s| Some(s.as_str())).collect();
        delete_unreferenced_urls(state, old_media_urls, &keep_refs).await;
    }
    Ok(build_project_detail(submitted, apps))
}
