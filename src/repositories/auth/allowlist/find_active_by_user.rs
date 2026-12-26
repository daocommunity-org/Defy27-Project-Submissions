//! Finds an active `allowlist` entry bound to `user_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::allowlist;

/// Finds an active (`revoked_at IS NULL`) `allowlist` entry bound to `user_id`.
pub async fn find_active_allowlist_by_user_id<C: ConnectionTrait>(
    db: &C,
    user_id: Uuid,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find()
        .filter(allowlist::Column::UserId.eq(user_id))
        .filter(allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}
