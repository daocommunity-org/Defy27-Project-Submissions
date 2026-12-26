//! Locks and fetches a sponsor organization by ID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::sponsors;

/// Fetches the sponsor organization matching `id` with `FOR UPDATE` row locking.
pub async fn find_sponsor_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<sponsors::Model>, DbErr> {
    sponsors::Entity::find_by_id(id)
        .lock_exclusive()
        .one(db)
        .await
}
