//! Corrects the email address on an unbound, active `allowlist` entry.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::access::{AccessEntryDto, UpdateAccessEmailRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::RolePolicy;
use crate::models::allowlist;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;

/// Updates the email of an unbound active allowlist entry and records an audit log.
pub async fn update_access_email(
    state: &AppState,
    auth: &AuthContext,
    access_id: Uuid,
    req: UpdateAccessEmailRequest,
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

    let new_email = req.email.trim().to_lowercase();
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

    if target.revoked_at.is_some() {
        return Err(AppError::Conflict(
            "cannot edit email of a revoked allowlist entry".to_string(),
        ));
    }

    if target.user_id.is_some() {
        return Err(AppError::Conflict(
            "cannot edit email after user has already signed in".to_string(),
        ));
    }

    if target.email.trim() == new_email {
        return Err(AppError::Conflict(
            "new email matches the existing allowlist email".to_string(),
        ));
    }

    if auth_repo::find_active_admin_allowlist_unlocked(&txn, &new_email)
        .await?
        .is_some()
        || auth_repo::find_any_allowlist_by_email(&txn, &new_email)
            .await?
            .is_some_and(|found| found.id != target.id)
    {
        return Err(AppError::Conflict(
            "new email already exists in allowlist".to_string(),
        ));
    }

    let old_email = target.email.clone();
    let mut active: allowlist::ActiveModel = target.into();
    active.email = Set(new_email.clone());
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = auth_repo::update_allowlist(&txn, active)
        .await
        .map_err(|err| {
            if is_unique_violation(&err) {
                AppError::Conflict("new email already exists in allowlist".to_string())
            } else {
                AppError::Database(err)
            }
        })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "ALLOWLIST_EMAIL_UPDATED",
        "allowlist",
        Some(updated.id),
        Some(reason),
        json!({
            "oldEmail": old_email,
            "newEmail": new_email,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(AccessEntryDto::from(updated))
}
