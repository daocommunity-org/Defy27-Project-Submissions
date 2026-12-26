//! Transactional actor role re-verification to prevent TOCTOU races with concurrent revocation.

use sea_orm::ConnectionTrait;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;

/// Re-verifies the actor's user record, allowlist/admin row (locked `FOR UPDATE`), dual-role
/// exclusivity, sponsor linkage, and `allowed` role membership inside an active DB transaction.
///
/// Returns the actor's live [`PlatformRole`] when authorized.
pub async fn reverify_actor_role<C: ConnectionTrait>(
    txn: &C,
    auth: &AuthContext,
    allowed: &[PlatformRole],
) -> AppResult<PlatformRole> {
    let user = auth_repo::find_user_by_id(txn, auth.user.id)
        .await?
        .filter(|u| u.disabled_at.is_none())
        .ok_or(AppError::Unauthenticated)?;

    let live_role = if auth.session.admin_access == Some(true) {
        let admin = auth_repo::find_admin_singleton_for_update(txn)
            .await?
            .ok_or(AppError::Unauthenticated)?;

        if admin.revoked_at.is_some() || admin.user_id != Some(user.id) {
            return Err(AppError::Unauthenticated);
        }

        if auth_repo::find_active_allowlist_by_user_id(txn, user.id)
            .await?
            .is_some()
        {
            return Err(AppError::Unauthenticated);
        }

        PlatformRole::Admin
    } else if let Some(allowlist_id) = auth.session.allowlist_id {
        let entry = auth_repo::find_allowlist_by_id_for_update(txn, allowlist_id)
            .await?
            .ok_or(AppError::Unauthenticated)?;

        if entry.revoked_at.is_some() || entry.user_id != Some(user.id) {
            return Err(AppError::Unauthenticated);
        }

        if auth_repo::find_active_admin_by_user_id(txn, user.id)
            .await?
            .is_some()
        {
            return Err(AppError::Unauthenticated);
        }

        if entry.role == PlatformRole::Sponsor && entry.sponsor_id.is_none() {
            return Err(AppError::Unauthenticated);
        }

        entry.role
    } else {
        return Err(AppError::Unauthenticated);
    };

    if !allowed.contains(&live_role) {
        return Err(AppError::Forbidden(format!(
            "role `{live_role:?}` is not permitted to perform this operation"
        )));
    }

    Ok(live_role)
}
