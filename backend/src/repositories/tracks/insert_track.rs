//! Inserts a new track row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::tracks;

/// Inserts `model` into `tracks` and returns the persisted row.
pub async fn insert_track<C: ConnectionTrait>(
    db: &C,
    model: tracks::ActiveModel,
) -> Result<tracks::Model, DbErr> {
    model.insert(db).await
}
