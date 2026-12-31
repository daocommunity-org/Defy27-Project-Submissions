//! Fetches a project by its UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait};
use uuid::Uuid;

use crate::models::projects;

/// Returns the project with the given `id`, if present.
pub async fn find_project_by_id<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
) -> Result<Option<projects::Model>, DbErr> {
    projects::Entity::find_by_id(project_id).one(db).await
}
