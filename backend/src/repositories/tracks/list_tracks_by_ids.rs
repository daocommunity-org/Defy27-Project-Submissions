//! Batch fetches `tracks` rows by UUIDs.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::tracks;

/// Returns all tracks whose IDs are in `track_ids`.
pub async fn list_tracks_by_ids<C: ConnectionTrait>(
    db: &C,
    track_ids: &[Uuid],
) -> Result<Vec<tracks::Model>, DbErr> {
    if track_ids.is_empty() {
        return Ok(Vec::new());
    }

    tracks::Entity::find()
        .filter(tracks::Column::Id.is_in(track_ids.iter().copied()))
        .all(db)
        .await
}
