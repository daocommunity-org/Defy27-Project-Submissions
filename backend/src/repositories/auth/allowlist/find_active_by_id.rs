//! Finds an active `allowlist` entry by primary key.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::allowlist;

/// Finds an active (`revoked_at IS NULL`) `allowlist` entry by `id`.
pub async fn find_active_allowlist_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find_by_id(id)
        .filter(allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}
