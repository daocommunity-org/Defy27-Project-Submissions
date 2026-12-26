//! Locks and returns the singleton `admin_login_allowlist` row regardless of `revoked_at`.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};

use crate::models::admin_login_allowlist;

/// Fetches the singleton `admin_login_allowlist` row (`singleton = true`) with `FOR UPDATE`.
pub async fn find_admin_singleton_for_update<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<admin_login_allowlist::Model>, DbErr> {
    admin_login_allowlist::Entity::find_by_id(true)
        .lock_exclusive()
        .one(db)
        .await
}
