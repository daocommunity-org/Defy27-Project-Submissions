//! Locks and fetches the singleton `event_settings` row.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};

use crate::models::event_settings;

/// Fetches the singleton `event_settings` row with `FOR UPDATE` row locking.
pub async fn find_event_settings_for_update<C: ConnectionTrait>(
    db: &C,
) -> Result<Option<event_settings::Model>, DbErr> {
    event_settings::Entity::find_by_id(true)
        .lock_exclusive()
        .one(db)
        .await
}
