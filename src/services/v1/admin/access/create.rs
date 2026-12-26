//! Adds a single email with its assigned role (and optional `sponsorId`) to `allowlist`.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::access::{AccessEntryDto, CreateAccessRequest};
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::RolePolicy;
use crate::models::allowlist;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::repositories::sponsors as sponsors_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::validate_role_and_sponsor;

/// Creates a new `allowlist` entry, enforcing role hierarchy, sponsor org existence, and dual-role exclusivity.
pub async fn create_access(
    state: &AppState,
    auth: &AuthContext,
    req: CreateAccessRequest,
) -> AppResult<AccessEntryDto> {
    validate_role_and_sponsor(req.role, req.sponsor_id)?;
    RolePolicy::ensure_can_manage_target(auth.role, req.role)?;

    let email = req.email.trim().to_lowercase();
    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;
    auth_repo::lock_admin_allowlist_boundary(&txn, false).await?;

    let live_role =
        reverify_actor_role(&txn, auth, &[PlatformRole::Admin, PlatformRole::Oc]).await?;
    RolePolicy::ensure_can_manage_target(live_role, req.role)?;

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

    if auth_repo::find_active_admin_allowlist_unlocked(&txn, &email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "email already holds the root ADMIN role".to_string(),
        ));
    }

    if auth_repo::find_any_allowlist_by_email(&txn, &email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "email already exists in allowlist".to_string(),
        ));
    }

    let model = auth_repo::insert_allowlist(
        &txn,
        allowlist::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email.clone()),
            role: Set(req.role),
            sponsor_id: Set(req.sponsor_id),
            user_id: Set(None),
            created_at: Set(now),
            created_by: Set(auth.user.id),
            updated_at: Set(now),
            updated_by: Set(None),
            revoked_at: Set(None),
        },
    )
    .await
    .map_err(|err| {
        if is_unique_violation(&err) {
            AppError::Conflict("email already exists in allowlist".to_string())
        } else {
            AppError::Database(err)
        }
    })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "ALLOWLIST_CREATED",
        "allowlist",
        Some(model.id),
        None,
        json!({
            "email": email,
            "role": req.role,
            "sponsorId": req.sponsor_id,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(AccessEntryDto::from(model))
}
