//! Updates an existing sponsor track application row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::project_sponsor_applications;

/// Updates `model` in `project_sponsor_applications` and returns the updated row.
pub async fn update_project_sponsor_application<C: ConnectionTrait>(
    db: &C,
    model: project_sponsor_applications::ActiveModel,
) -> Result<project_sponsor_applications::Model, DbErr> {
    model.update(db).await
}
