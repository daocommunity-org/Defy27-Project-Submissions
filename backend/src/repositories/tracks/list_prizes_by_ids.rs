//! Batch fetches `track_prizes` rows by UUIDs.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::track_prizes;

/// Returns all track prizes whose IDs are in `prize_ids`.
pub async fn list_prizes_by_ids<C: ConnectionTrait>(
    db: &C,
    prize_ids: &[Uuid],
) -> Result<Vec<track_prizes::Model>, DbErr> {
    if prize_ids.is_empty() {
        return Ok(Vec::new());
    }

    track_prizes::Entity::find()
        .filter(track_prizes::Column::Id.is_in(prize_ids.iter().copied()))
        .all(db)
        .await
}
