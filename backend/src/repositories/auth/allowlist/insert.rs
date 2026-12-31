//! Inserts a new `allowlist` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::allowlist;

/// Inserts a new `allowlist` entry within the caller's connection or transaction.
pub async fn insert_allowlist<C: ConnectionTrait>(
    db: &C,
    model: allowlist::ActiveModel,
) -> Result<allowlist::Model, DbErr> {
    model.insert(db).await
}
