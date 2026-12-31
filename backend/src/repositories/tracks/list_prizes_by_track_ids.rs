//! Batch-fetches prizes for multiple track IDs (zero N+1).

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::track_prizes;

/// Returns all prizes belonging to `track_ids`, ordered by `(display_order, created_at, id)`.
pub async fn list_prizes_by_track_ids<C: ConnectionTrait>(
    db: &C,
    track_ids: &[Uuid],
) -> Result<Vec<track_prizes::Model>, DbErr> {
    if track_ids.is_empty() {
        return Ok(Vec::new());
    }
    track_prizes::Entity::find()
        .filter(track_prizes::Column::TrackId.is_in(track_ids.iter().copied()))
        .order_by(track_prizes::Column::DisplayOrder, Order::Asc)
        .order_by(track_prizes::Column::CreatedAt, Order::Asc)
        .order_by(track_prizes::Column::Id, Order::Asc)
        .all(db)
        .await
}
