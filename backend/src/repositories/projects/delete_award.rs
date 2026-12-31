//! Deletes a `project_awards` row by `(project_id, prize_id)`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::project_awards;

/// Deletes the award linking `project_id` and `prize_id`, returning rows affected.
pub async fn delete_project_award<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
    prize_id: Uuid,
) -> Result<u64, DbErr> {
    let result = project_awards::Entity::delete_many()
        .filter(project_awards::Column::ProjectId.eq(project_id))
        .filter(project_awards::Column::PrizeId.eq(prize_id))
        .exec(db)
        .await?;

    Ok(result.rows_affected)
}
