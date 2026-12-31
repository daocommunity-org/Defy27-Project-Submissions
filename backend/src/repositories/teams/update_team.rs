//! Updates an existing team row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::teams;

/// Updates an existing row in `teams` and returns the persisted model.
pub async fn update_team<C: ConnectionTrait>(
    db: &C,
    active: teams::ActiveModel,
) -> Result<teams::Model, DbErr> {
    active.update(db).await
}
