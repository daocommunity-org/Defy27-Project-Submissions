//! Locks and fetches a team by exact uppercase join code.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};

use crate::models::teams;

/// Fetches the team matching `join_code` with `FOR UPDATE` row locking.
pub async fn find_team_by_join_code_for_update<C: ConnectionTrait>(
    db: &C,
    join_code: &str,
) -> Result<Option<teams::Model>, DbErr> {
    teams::Entity::find()
        .filter(teams::Column::JoinCode.eq(join_code))
        .lock_exclusive()
        .one(db)
        .await
}
