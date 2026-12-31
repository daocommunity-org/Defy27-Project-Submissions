//! Fetches a sponsor organization by ID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::sponsors;

/// Returns the sponsor organization matching `id`, if it exists.
pub async fn find_sponsor_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<sponsors::Model>, DbErr> {
    sponsors::Entity::find_by_id(id).one(db).await
}
