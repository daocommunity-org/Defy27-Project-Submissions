//! Lists sponsor track applications belonging to a project.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::project_sponsor_applications;

/// Returns all sponsor applications for `project_id` ordered by `(created_at, id)`.
pub async fn list_project_sponsor_applications<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
) -> Result<Vec<project_sponsor_applications::Model>, DbErr> {
    project_sponsor_applications::Entity::find()
        .filter(project_sponsor_applications::Column::ProjectId.eq(project_id))
        .order_by(project_sponsor_applications::Column::CreatedAt, Order::Asc)
        .order_by(project_sponsor_applications::Column::Id, Order::Asc)
        .all(db)
        .await
}
