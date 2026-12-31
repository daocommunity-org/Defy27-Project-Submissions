//! Deletes a team row (cascading to `team_members`).

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::teams;

/// Deletes the team matching `id` and returns the number of deleted rows.
pub async fn delete_team<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<u64, DbErr> {
    let res = teams::Entity::delete_by_id(id).exec(db).await?;
    Ok(res.rows_affected)
}
