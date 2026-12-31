//! Locks and fetches a track prize scoped to both `prize_id` and `track_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::models::track_prizes;

/// Fetches the prize matching `(prize_id, track_id)` with `FOR UPDATE` row locking.
pub async fn find_prize_by_id_and_track_for_update<C: ConnectionTrait>(
    db: &C,
    track_id: Uuid,
    prize_id: Uuid,
) -> Result<Option<track_prizes::Model>, DbErr> {
    track_prizes::Entity::find_by_id(prize_id)
        .filter(track_prizes::Column::TrackId.eq(track_id))
        .lock_exclusive()
        .one(db)
        .await
}
