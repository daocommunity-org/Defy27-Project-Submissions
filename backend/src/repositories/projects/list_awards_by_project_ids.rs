//! Batch fetches `project_awards` rows for multiple projects.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::project_awards;

/// Returns all awards assigned to projects in `project_ids`, ordered by `created_at ASC, id ASC`.
pub async fn list_awards_by_project_ids<C: ConnectionTrait>(
    db: &C,
    project_ids: &[Uuid],
) -> Result<Vec<project_awards::Model>, DbErr> {
    if project_ids.is_empty() {
        return Ok(Vec::new());
    }

    project_awards::Entity::find()
        .filter(project_awards::Column::ProjectId.is_in(project_ids.iter().copied()))
        .order_by(project_awards::Column::CreatedAt, Order::Asc)
        .order_by(project_awards::Column::Id, Order::Asc)
        .all(db)
        .await
}
