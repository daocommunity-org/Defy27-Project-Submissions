//! Deletes all sponsor track applications belonging to a project.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::project_sponsor_applications;

/// Removes all sponsor application rows for `project_id`.
pub async fn delete_project_sponsor_applications<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
) -> Result<u64, DbErr> {
    let res = project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.eq(project_id))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
