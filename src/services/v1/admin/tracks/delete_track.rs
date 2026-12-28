//! Deletes a hackathon track and cascades its prizes (root `ADMIN` only).

use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::projects as projects_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;

/// Deletes a track under `FOR UPDATE` locking (cascading prizes) and records `TRACK_DELETED`.
pub async fn delete_track(state: &AppState, auth: &AuthContext, track_id: Uuid) -> AppResult<()> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;
    tracks_repo::lock_track_project_boundary(&txn, true).await?;

    let existing = tracks_repo::find_track_by_id_for_update(&txn, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    if projects_repo::has_submitted_project_referencing_track(&txn, existing.id).await? {
        return Err(AppError::Conflict(
            "cannot delete a track referenced by submitted projects".to_string(),
        ));
    }

    let prize_count = tracks_repo::count_prizes_by_track(&txn, existing.id).await?;
    tracks_repo::delete_track(&txn, existing.id).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_DELETED",
        "tracks",
        Some(existing.id),
        None,
        json!({
            "name": &existing.name,
            "kind": existing.kind,
            "deletedPrizeCount": prize_count,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}
