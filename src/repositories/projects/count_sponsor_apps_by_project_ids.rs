//! Batch counts sponsor track applications grouped by `project_id`.

use std::collections::HashMap;

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::models::project_sponsor_applications;

/// Returns a map of `project_id -> sponsor_application_count` using a single SQL `GROUP BY` query.
pub async fn count_sponsor_apps_by_project_ids<C: ConnectionTrait>(
    db: &C,
    project_ids: &[Uuid],
) -> Result<HashMap<Uuid, u64>, DbErr> {
    if project_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows: Vec<(Uuid, i64)> = project_sponsor_applications::Entity::find()
        .select_only()
        .column(project_sponsor_applications::Column::ProjectId)
        .column_as(Expr::cust("COUNT(*)"), "app_count")
        .filter(project_sponsor_applications::Column::ProjectId.is_in(project_ids.iter().copied()))
        .group_by(project_sponsor_applications::Column::ProjectId)
        .into_tuple()
        .all(db)
        .await?;

    Ok(rows
        .into_iter()
        .map(|(pid, count)| (pid, u64::try_from(count).unwrap_or(0)))
        .collect())
}
