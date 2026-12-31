//! Atomically consumes an `oauth_login_attempts` row.

use chrono::{DateTime, FixedOffset};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect,
    Set,
};

use crate::models::oauth_login_attempts;

/// Finds an unconsumed, non-expired OAuth login attempt under `FOR UPDATE` and marks `consumed_at`.
pub async fn consume_oauth_attempt<C: ConnectionTrait>(
    db: &C,
    state_hash: Vec<u8>,
    binding_hash: Vec<u8>,
    now: DateTime<FixedOffset>,
) -> Result<Option<oauth_login_attempts::Model>, DbErr> {
    let row = oauth_login_attempts::Entity::find()
        .filter(oauth_login_attempts::Column::StateHash.eq(state_hash))
        .filter(oauth_login_attempts::Column::BrowserBindingHash.eq(binding_hash))
        .filter(oauth_login_attempts::Column::ConsumedAt.is_null())
        .filter(oauth_login_attempts::Column::ExpiresAt.gt(now))
        .lock_exclusive()
        .one(db)
        .await?;

    let Some(attempt) = row else {
        return Ok(None);
    };

    let mut active: oauth_login_attempts::ActiveModel = attempt.into();
    active.consumed_at = Set(Some(now));
    active.update(db).await.map(Some)
}
