//! Binds `user_id` onto an `allowlist` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr, Set};
use uuid::Uuid;

use crate::models::allowlist;

/// Binds `user_id` onto an `allowlist` row.
pub async fn bind_allowlist_user<C: ConnectionTrait>(
    db: &C,
    entry: allowlist::Model,
    user_id: Uuid,
) -> Result<allowlist::Model, DbErr> {
    let mut active: allowlist::ActiveModel = entry.into();
    active.user_id = Set(Some(user_id));
    active.update(db).await
}
