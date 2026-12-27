//! Inserts a new team membership row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::team_members;

/// Inserts a new row into `team_members` and returns the persisted model.
pub async fn insert_team_member<C: ConnectionTrait>(
    db: &C,
    active: team_members::ActiveModel,
) -> Result<team_members::Model, DbErr> {
    active.insert(db).await
}
