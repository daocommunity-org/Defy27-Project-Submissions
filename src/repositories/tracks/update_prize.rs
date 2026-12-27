//! Updates an existing track prize row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::track_prizes;

/// Updates `model` in `track_prizes` and returns the updated row.
pub async fn update_prize<C: ConnectionTrait>(
    db: &C,
    model: track_prizes::ActiveModel,
) -> Result<track_prizes::Model, DbErr> {
    model.update(db).await
}
