//! Fetches the singleton `event_settings` row.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};

use crate::models::event_settings;

/// Fetches the singleton `event_settings` row, or `None` if not yet configured.
pub async fn find_event_settings<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<event_settings::Model>, DbErr> {
    event_settings::Entity::find_by_id(true).one(db).await
}
