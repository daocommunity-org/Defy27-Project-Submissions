//! Locks and fetches an active `allowlist` entry by bound `user_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::models::allowlist;

/// Fetches the active (`revoked_at IS NULL`) allowlist entry bound to `user_id` with `FOR UPDATE`.
pub async fn find_active_allowlist_by_user_id_for_update<C: ConnectionTrait>(
    db: &C,
    user_id: Uuid,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find()
        .filter(allowlist::Column::UserId.eq(user_id))
        .filter(allowlist::Column::RevokedAt.is_null())
        .lock_exclusive()
        .one(db)
        .await
}
