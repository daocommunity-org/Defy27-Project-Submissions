//! Updates an existing project row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::projects;

/// Updates `model` in `projects` and returns the updated row.
pub async fn update_project<C: ConnectionTrait>(
    db: &C,
    model: projects::ActiveModel,
) -> Result<projects::Model, DbErr> {
    model.update(db).await
}
