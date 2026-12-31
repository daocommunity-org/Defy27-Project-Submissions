//! Locks and fetches a user account by ID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::users;

/// Fetches the user matching `id` with `FOR UPDATE` row locking.
pub async fn find_user_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<users::Model>, DbErr> {
    users::Entity::find_by_id(id).lock_exclusive().one(db).await
}
