//! Locks and fetches a project by its owning team UUID.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::models::projects;

/// Fetches the project belonging to `team_id` with `FOR UPDATE` row locking.
pub async fn find_project_by_team_id_for_update<C: ConnectionTrait>(
    db: &C,
    team_id: Uuid,
) -> Result<Option<projects::Model>, DbErr> {
    projects::Entity::find()
        .filter(projects::Column::TeamId.eq(team_id))
        .lock_exclusive()
        .one(db)
        .await
}
