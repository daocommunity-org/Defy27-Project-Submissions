//! Fetches a track by UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::tracks;

/// Returns the track matching `id`, if it exists.
pub async fn find_track_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<tracks::Model>, DbErr> {
    tracks::Entity::find_by_id(id).one(db).await
}
