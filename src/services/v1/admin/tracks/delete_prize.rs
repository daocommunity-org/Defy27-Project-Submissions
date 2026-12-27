//! Deletes a prize tier scoped to `(track_id, prize_id)` (root `ADMIN` only).

use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;

/// Deletes a prize scoped to `track_id` and records `TRACK_PRIZE_DELETED`.
pub async fn delete_track_prize(
    state: &AppState,
    auth: &AuthContext,
    track_id: Uuid,
    prize_id: Uuid,
) -> AppResult<()> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let track = tracks_repo::find_track_by_id_for_update(&txn, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    let deleted = tracks_repo::delete_prize(&txn, track.id, prize_id).await?;
    if deleted == 0 {
        return Err(AppError::NotFound("track prize not found".to_string()));
    }

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_PRIZE_DELETED",
        "track_prizes",
        Some(prize_id),
        None,
        json!({ "trackId": track.id }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}
