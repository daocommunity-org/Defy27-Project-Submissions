//! Assigns a winner prize tag (`track_prizes.id`) to a `SUBMITTED` project.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AwardProjectRequest;
use crate::dto::v1::projects::ProjectAwardDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use crate::models::project_awards;
use crate::repositories::projects as projects_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;

/// Atomically awards `req.prize_id` to `project_id` (root `ADMIN` only) and records `PROJECT_AWARD_ASSIGNED`.
///
/// Lock serialization relies on `reverify_actor_role` locking the singleton `admin_login_allowlist` row.
/// If multiple concurrent admins are ever introduced, revisit lock ordering against `tracks`/`track_prizes`.
pub async fn assign_project_award(
    state: &AppState,
    auth: &AuthContext,
    project_id: Uuid,
    req: AwardProjectRequest,
) -> AppResult<ProjectAwardDto> {
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let project = projects_repo::find_project_by_id_for_update(&txn, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    if project.status != ProjectStatus::Submitted {
        return Err(AppError::Conflict(
            "only SUBMITTED projects can receive awards".to_string(),
        ));
    }

    let prize = tracks_repo::find_prize_by_id_for_update(&txn, req.prize_id)
        .await?
        .ok_or_else(|| AppError::NotFound("prize not found".to_string()))?;

    if let Some(existing) = projects_repo::find_project_award_by_prize_id(&txn, prize.id).await? {
        if existing.project_id == project.id {
            return Err(AppError::Conflict(
                "project already has this prize awarded".to_string(),
            ));
        }
        return Err(AppError::Conflict(
            "prize has already been awarded to another project".to_string(),
        ));
    }

    let now = Utc::now().fixed_offset();

    let track = tracks_repo::find_track_by_id(&txn, prize.track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    match track.kind {
        TrackKind::Main => {
            if project.main_track_id != Some(track.id) {
                return Err(AppError::Conflict(
                    "project did not apply to this main track".to_string(),
                ));
            }
        }
        TrackKind::Sponsor => {
            let apps = projects_repo::list_project_sponsor_applications(&txn, project.id).await?;
            if !apps.iter().any(|app| app.track_id == track.id) {
                return Err(AppError::Conflict(
                    "project did not apply to this sponsor track".to_string(),
                ));
            }
        }
    }

    let sponsor_name = if let Some(sid) = track.sponsor_id {
        tracks_repo::list_sponsors_by_ids(&txn, &[sid])
            .await?
            .into_iter()
            .next()
            .map(|s| s.name)
    } else {
        None
    };

    let active = project_awards::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(project.id),
        prize_id: Set(prize.id),
        created_at: Set(now),
        created_by: Set(auth.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    };

    let inserted = match projects_repo::insert_project_award(&txn, active).await {
        Ok(row) => row,
        Err(err) if is_unique_violation(&err) => {
            return Err(AppError::Conflict(
                "prize has already been awarded".to_string(),
            ));
        }
        Err(err) => return Err(err.into()),
    };

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_AWARD_ASSIGNED",
        "project",
        Some(project.id),
        None,
        json!({
            "awardId": inserted.id,
            "prizeId": prize.id,
            "trackId": track.id,
            "prizeName": prize.prize_name,
            "prize": prize.prize,
        }),
    )
    .await?;

    txn.commit().await?;

    Ok(ProjectAwardDto {
        award_id: inserted.id,
        prize_id: prize.id,
        track_id: track.id,
        track_name: track.name,
        track_kind: track.kind,
        sponsor_id: track.sponsor_id,
        sponsor_name,
        prize_name: prize.prize_name,
        prize: prize.prize,
        awarded_at: inserted.created_at,
    })
}
