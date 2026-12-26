//! Finds an active singleton `admin_login_allowlist` entry bound to `user_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::admin_login_allowlist;

/// Finds an active (`revoked_at IS NULL`) singleton admin allowlist entry bound to `user_id`.
pub async fn find_active_admin_by_user_id<C: ConnectionTrait>(
    db: &C,
    user_id: Uuid,
) -> Result<Option<admin_login_allowlist::Model>, DbErr> {
    admin_login_allowlist::Entity::find_by_id(true)
        .filter(admin_login_allowlist::Column::UserId.eq(user_id))
        .filter(admin_login_allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}
