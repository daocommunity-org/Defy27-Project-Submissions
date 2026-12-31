//! Updates an existing `allowlist` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::allowlist;

/// Persists changes to an `allowlist` entry within the caller's connection or transaction.
pub async fn update_allowlist<C: ConnectionTrait>(
    db: &C,
    model: allowlist::ActiveModel,
) -> Result<allowlist::Model, DbErr> {
    model.update(db).await
}
