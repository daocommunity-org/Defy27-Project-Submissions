//! Restores a soft-revoked `allowlist` entry without reviving previously revoked sessions.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::access::AccessEntryDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::RolePolicy;
use crate::models::allowlist;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;

/// Clears `revoked_at` on an allowlist entry after dual-role checks and records `ALLOWLIST_RESTORED`.
pub async fn restore_access(
    state: &AppState,
    auth: &AuthContext,
    access_id: Uuid,
    req: ReasonRequest,
) -> AppResult<AccessEntryDto> {
    let reason = req.reason.trim().to_string();
    if reason.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Reason is required".to_string(),
            fields: vec![FieldError {
                path: "reason".to_string(),
                code: "required".to_string(),
                message: "Must be between 1 and 500 characters".to_string(),
            }],
        });
    }

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;
    auth_repo::lock_admin_allowlist_boundary(&txn, false).await?;

    // Fast non-locking role check prevents OC-vs-OC FOR UPDATE deadlocks.
    let preview = auth_repo::find_allowlist_by_id(&txn, access_id)
        .await?
        .ok_or_else(|| AppError::NotFound("allowlist entry not found".to_string()))?;
    RolePolicy::ensure_can_manage_target(auth.role, preview.role)?;

    let live_role =
        reverify_actor_role(&txn, auth, &[PlatformRole::Admin, PlatformRole::Oc]).await?;

    let target = auth_repo::find_allowlist_by_id_for_update(&txn, access_id)
        .await?
        .ok_or_else(|| AppError::NotFound("allowlist entry not found".to_string()))?;

    RolePolicy::ensure_can_manage_target(live_role, target.role)?;

    if target.revoked_at.is_none() {
        return Err(AppError::Conflict(
            "allowlist entry is already active".to_string(),
        ));
    }

    if auth_repo::find_active_admin_allowlist_unlocked(&txn, &target.email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "email currently holds the root ADMIN role".to_string(),
        ));
    }

    if let Some(uid) = target.user_id
        && auth_repo::find_active_admin_by_user_id(&txn, uid)
            .await?
            .is_some()
    {
        return Err(AppError::Conflict(
            "user currently holds the root ADMIN role".to_string(),
        ));
    }

    let target_email = target.email.clone();
    let target_role = target.role;

    let mut active: allowlist::ActiveModel = target.into();
    active.revoked_at = Set(None);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = auth_repo::update_allowlist(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "ALLOWLIST_RESTORED",
        "allowlist",
        Some(updated.id),
        Some(reason),
        json!({
            "email": target_email,
            "role": target_role,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(AccessEntryDto::from(updated))
}
