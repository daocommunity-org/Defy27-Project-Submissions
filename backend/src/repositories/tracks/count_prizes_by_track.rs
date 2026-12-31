//! Counts prizes belonging to a track.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait, QueryFilter};
use uuid::Uuid;

use crate::models::track_prizes;

/// Returns the number of prizes currently attached to `track_id`.
pub async fn count_prizes_by_track<C: ConnectionTrait>(
    db: &C,
    track_id: Uuid,
) -> Result<u64, DbErr> {
    track_prizes::Entity::find()
        .filter(track_prizes::Column::TrackId.eq(track_id))
        .count(db)
        .await
}
