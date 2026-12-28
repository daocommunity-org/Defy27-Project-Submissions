//! Removes a winner prize tag from a project.

use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::projects as projects_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;

/// Atomically removes the award linking `project_id` and `prize_id` (root `ADMIN` only).
pub async fn remove_project_award(
    state: &AppState,
    auth: &AuthContext,
    project_id: Uuid,
    prize_id: Uuid,
) -> AppResult<()> {
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    projects_repo::find_project_by_id_for_update(&txn, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    let deleted = projects_repo::delete_project_award(&txn, project_id, prize_id).await?;
    if deleted == 0 {
        return Err(AppError::NotFound("award not found".to_string()));
    }

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_AWARD_REMOVED",
        "project",
        Some(project_id),
        None,
        json!({
            "prizeId": prize_id,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}
