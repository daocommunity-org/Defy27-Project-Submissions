//! Locks and fetches a `track_prizes` row by its UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::track_prizes;

/// Fetches a single prize by ID with `FOR UPDATE` row locking.
pub async fn find_prize_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    prize_id: Uuid,
) -> Result<Option<track_prizes::Model>, DbErr> {
    track_prizes::Entity::find_by_id(prize_id)
        .lock_exclusive()
        .one(db)
        .await
}
