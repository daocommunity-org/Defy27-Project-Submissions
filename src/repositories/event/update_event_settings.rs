//! Updates the singleton `event_settings` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::event_settings;

/// Updates the singleton `event_settings` row and returns the persisted model.
pub async fn update_event_settings<C: ConnectionTrait>(
    db: &C,
    active: event_settings::ActiveModel,
) -> Result<event_settings::Model, DbErr> {
    active.update(db).await
}
