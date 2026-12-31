//! Re-enables a disabled user account without reviving previously revoked sessions (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::users::AdminUserStatusDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::users;
use crate::repositories::auth as auth_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::validation::validate_reason;

/// Clears `users.disabled_at` and logs `USER_ENABLED` (old revoked sessions stay dead).
pub async fn enable_user(
    state: &AppState,
    auth: &AuthContext,
    user_id: Uuid,
    req: ReasonRequest,
) -> AppResult<AdminUserStatusDto> {
    let reason = validate_reason(&req.reason)?;
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let user = auth_repo::find_user_by_id_for_update(&txn, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;

    if user.disabled_at.is_none() {
        return Err(AppError::Conflict("user is not disabled".to_string()));
    }

    let now = Utc::now().fixed_offset();
    let email = user.email.clone();
    let mut active: users::ActiveModel = user.into();
    active.disabled_at = Set(None);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));
    let updated = auth_repo::update_user(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "USER_ENABLED",
        "user",
        Some(user_id),
        Some(reason),
        json!({
            "email": email,
        }),
    )
    .await?;

    txn.commit().await?;

    Ok(AdminUserStatusDto {
        id: updated.id,
        email: updated.email,
        display_name: updated.display_name,
        disabled_at: updated.disabled_at,
        updated_at: updated.updated_at,
        updated_by: updated.updated_by,
        revoked_sessions: 0,
    })
}
