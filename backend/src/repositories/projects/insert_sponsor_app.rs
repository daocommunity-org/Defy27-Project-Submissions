//! Inserts a sponsor track application row for a project.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::project_sponsor_applications;

/// Inserts `model` into `project_sponsor_applications` and returns the persisted row.
pub async fn insert_project_sponsor_application<C: ConnectionTrait>(
    db: &C,
    model: project_sponsor_applications::ActiveModel,
) -> Result<project_sponsor_applications::Model, DbErr> {
    model.insert(db).await
}
