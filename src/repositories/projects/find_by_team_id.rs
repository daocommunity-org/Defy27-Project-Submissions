//! Fetches a project by its owning team UUID.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::projects;

/// Returns the project belonging to `team_id`, if it exists.
pub async fn find_project_by_team_id<C: ConnectionTrait>(
    db: &C,
    team_id: Uuid,
) -> Result<Option<projects::Model>, DbErr> {
    projects::Entity::find()
        .filter(projects::Column::TeamId.eq(team_id))
        .one(db)
        .await
}
