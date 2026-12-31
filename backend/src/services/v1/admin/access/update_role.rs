//! Changes an allowlist entry's role (`ADMIN` only) and immediately revokes active sessions.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::access::{AccessEntryDto, UpdateAccessRoleRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::allowlist;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::repositories::sponsors as sponsors_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::validation::validate_role_and_sponsor;

/// Updates an allowlist entry's role/sponsor linkage (`ADMIN` only), revokes active sessions, and audits the change.
pub async fn update_access_role(
    state: &AppState,
    auth: &AuthContext,
    access_id: Uuid,
    req: UpdateAccessRoleRequest,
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

    validate_role_and_sponsor(req.role, req.sponsor_id)?;

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let target = auth_repo::find_allowlist_by_id_for_update(&txn, access_id)
        .await?
        .ok_or_else(|| AppError::NotFound("allowlist entry not found".to_string()))?;

    if target.revoked_at.is_some() {
        return Err(AppError::Conflict(
            "cannot change role of a revoked allowlist entry".to_string(),
        ));
    }

    if target.role == req.role && target.sponsor_id == req.sponsor_id {
        return Err(AppError::Conflict(
            "allowlist entry already has the requested role and sponsor".to_string(),
        ));
    }

    if req.role == PlatformRole::Sponsor {
        let sponsor_id = req.sponsor_id.ok_or_else(|| {
            AppError::BadRequest("sponsorId is required for SPONSOR role".to_string())
        })?;
        if sponsors_repo::find_sponsor_by_id(&txn, sponsor_id)
            .await?
            .is_none()
        {
            return Err(AppError::NotFound(
                "sponsor organization not found".to_string(),
            ));
        }
    }

    let old_role = target.role;
    let old_sponsor_id = target.sponsor_id;
    let bound_user_id = target.user_id;

    let mut active: allowlist::ActiveModel = target.into();
    active.role = Set(req.role);
    active.sponsor_id = Set(req.sponsor_id);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = auth_repo::update_allowlist(&txn, active).await?;

    let revoked_sessions =
        auth_repo::revoke_sessions_by_allowlist_id(&txn, updated.id, now).await?;
    if let Some(uid) = bound_user_id {
        auth_repo::revoke_all_user_sessions(&txn, uid, now).await?;
    }

    record_audit(
        &txn,
        Some(auth.user.id),
        "ALLOWLIST_ROLE_CHANGED",
        "allowlist",
        Some(updated.id),
        Some(reason),
        json!({
            "oldRole": old_role,
            "newRole": req.role,
            "oldSponsorId": old_sponsor_id,
            "newSponsorId": req.sponsor_id,
            "revokedSessions": revoked_sessions,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(AccessEntryDto::from(updated))
}
