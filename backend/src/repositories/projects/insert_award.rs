//! Inserts a new `project_awards` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::project_awards;

/// Inserts `active` into `project_awards` and returns the persisted record.
pub async fn insert_project_award<C: ConnectionTrait>(
    db: &C,
    active: project_awards::ActiveModel,
) -> Result<project_awards::Model, DbErr> {
    active.insert(db).await
}
