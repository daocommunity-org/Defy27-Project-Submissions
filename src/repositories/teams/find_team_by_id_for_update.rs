//! Locks and fetches a team by ID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::teams;

/// Fetches the team matching `id` with `FOR UPDATE` row locking.
pub async fn find_team_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<teams::Model>, DbErr> {
    teams::Entity::find_by_id(id).lock_exclusive().one(db).await
}
