//! Inserts a new team row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::teams;

/// Inserts a new row into `teams` and returns the persisted model.
pub async fn insert_team<C: ConnectionTrait>(
    db: &C,
    active: teams::ActiveModel,
) -> Result<teams::Model, DbErr> {
    active.insert(db).await
}
