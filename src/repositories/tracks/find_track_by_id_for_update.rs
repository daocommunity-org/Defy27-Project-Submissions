//! Locks and fetches a track by UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::tracks;

/// Fetches the track matching `id` with `FOR UPDATE` row locking.
pub async fn find_track_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<tracks::Model>, DbErr> {
    tracks::Entity::find_by_id(id)
        .lock_exclusive()
        .one(db)
        .await
}
