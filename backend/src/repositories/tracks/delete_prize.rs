//! Deletes a track prize scoped to both `track_id` and `prize_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::track_prizes;

/// Deletes the prize matching `(prize_id, track_id)` and returns the affected row count.
pub async fn delete_prize<C: ConnectionTrait>(
    db: &C,
    track_id: Uuid,
    prize_id: Uuid,
) -> Result<u64, DbErr> {
    let res = track_prizes::Entity::delete_by_id(prize_id)
        .filter(track_prizes::Column::TrackId.eq(track_id))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
