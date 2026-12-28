//! Locks and fetches a project by its UUID.

use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QuerySelect};
use uuid::Uuid;

use crate::models::projects;

/// Fetches the project with the given `id` using `FOR UPDATE` row locking.
pub async fn find_project_by_id_for_update<C: ConnectionTrait>(
    db: &C,
    project_id: Uuid,
) -> Result<Option<projects::Model>, DbErr> {
    projects::Entity::find_by_id(project_id)
        .lock_exclusive()
        .one(db)
        .await
}
