//! Deletes a single sponsor track application row by UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::project_sponsor_applications;

/// Deletes the sponsor application matching `id` and returns the affected row count.
pub async fn delete_project_sponsor_application_by_id<C: ConnectionTrait>(
    db: &C,
    id: Uuid,
) -> Result<u64, DbErr> {
    let res = project_sponsor_applications::Entity::delete_by_id(id)
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
