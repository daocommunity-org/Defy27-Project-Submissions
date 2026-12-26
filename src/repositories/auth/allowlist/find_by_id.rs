//! Fetches an `allowlist` row by ID without acquiring a row lock.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::allowlist;

/// Looks up an `allowlist` entry by `id` (active or revoked) without locking.
pub async fn find_allowlist_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find_by_id(id).one(db).await
}
