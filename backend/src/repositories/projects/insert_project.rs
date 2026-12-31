//! Inserts a new project row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::projects;

/// Inserts `model` into `projects` and returns the persisted row.
pub async fn insert_project<C: ConnectionTrait>(
    db: &C,
    model: projects::ActiveModel,
) -> Result<projects::Model, DbErr> {
    model.insert(db).await
}
