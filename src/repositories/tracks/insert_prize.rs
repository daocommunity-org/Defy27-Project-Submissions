//! Inserts a new track prize row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::track_prizes;

/// Inserts `model` into `track_prizes` and returns the persisted row.
pub async fn insert_prize<C: ConnectionTrait>(
    db: &C,
    model: track_prizes::ActiveModel,
) -> Result<track_prizes::Model, DbErr> {
    model.insert(db).await
}
