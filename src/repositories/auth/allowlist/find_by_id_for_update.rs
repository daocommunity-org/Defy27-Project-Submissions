//! Locks and returns an `allowlist` row by ID regardless of `revoked_at`.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::allowlist;

/// Fetches an `allowlist` row by `id` with `FOR UPDATE` row locking.
pub async fn find_allowlist_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find_by_id(id)
        .lock_exclusive()
        .one(db)
        .await
}
