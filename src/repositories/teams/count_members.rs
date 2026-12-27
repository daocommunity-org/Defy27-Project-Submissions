//! Counts members belonging to a team.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, PaginatorTrait, QueryFilter};
use uuid::Uuid;

use crate::models::team_members;

/// Returns the current number of members in `team_id`.
pub async fn count_team_members<C: ConnectionTrait>(db: &C, team_id: Uuid) -> Result<u64, DbErr> {
    team_members::Entity::find()
        .filter(team_members::Column::TeamId.eq(team_id))
        .count(db)
        .await
}
