//! Updates an existing track row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::tracks;

/// Updates `model` in `tracks` and returns the updated row.
pub async fn update_track<C: ConnectionTrait>(
    db: &C,
    model: tracks::ActiveModel,
) -> Result<tracks::Model, DbErr> {
    model.update(db).await
}
