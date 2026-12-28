//! Batch counts team memberships grouped by `team_id`.

use std::collections::HashMap;

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::models::team_members;

/// Returns a map of `team_id -> member_count` using a single SQL `GROUP BY` query.
pub async fn count_members_by_team_ids<C: ConnectionTrait>(
    db: &C,
    team_ids: &[Uuid],
) -> Result<HashMap<Uuid, u64>, DbErr> {
    if team_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows: Vec<(Uuid, i64)> = team_members::Entity::find()
        .select_only()
        .column(team_members::Column::TeamId)
        .column_as(Expr::cust("COUNT(*)"), "member_count")
        .filter(team_members::Column::TeamId.is_in(team_ids.iter().copied()))
        .group_by(team_members::Column::TeamId)
        .into_tuple()
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(tid, count)| (tid, u64::try_from(count).unwrap_or(0)))
        .collect())
}
