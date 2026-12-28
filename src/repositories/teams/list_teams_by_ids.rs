//! Batch fetches `teams` rows by UUIDs.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::teams;

/// Returns all teams whose IDs are in `team_ids`.
pub async fn list_teams_by_ids<C: ConnectionTrait>(
    db: &C,
    team_ids: &[Uuid],
) -> Result<Vec<teams::Model>, DbErr> {
    if team_ids.is_empty() {
        return Ok(Vec::new());
    }

    teams::Entity::find()
        .filter(teams::Column::Id.is_in(team_ids.iter().copied()))
        .all(db)
        .await
}
