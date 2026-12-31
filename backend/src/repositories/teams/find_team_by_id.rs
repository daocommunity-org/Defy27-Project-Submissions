//! Fetches a team by ID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::teams;

/// Fetches the team matching `id`, if it exists.
pub async fn find_team_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<Option<teams::Model>, DbErr> {
    teams::Entity::find_by_id(id).one(db).await
}
