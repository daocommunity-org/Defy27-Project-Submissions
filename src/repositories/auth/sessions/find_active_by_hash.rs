//! Finds an active session by `token_hash`.

use chrono::{DateTime, FixedOffset};
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::sessions;

/// Finds an active (non-revoked, non-expired) session by `token_hash`.
pub async fn find_active_session_by_hash<C: ConnectionTrait>(
    db: &C,
    token_hash: Vec<u8>,
    now: DateTime<FixedOffset>,
) -> Result<Option<sessions::Model>, DbErr> {
    sessions::Entity::find()
        .filter(sessions::Column::TokenHash.eq(token_hash))
        .filter(sessions::Column::RevokedAt.is_null())
        .filter(sessions::Column::ExpiresAt.gt(now))
        .one(db)
        .await
}
