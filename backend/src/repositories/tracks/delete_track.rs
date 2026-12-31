//! Deletes a track by UUID (cascades `track_prizes`).

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::tracks;

/// Deletes the track matching `id` and returns the affected row count.
pub async fn delete_track<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<u64, DbErr> {
    let res = tracks::Entity::delete_by_id(id).exec(db).await?;
    Ok(res.rows_affected)
}
