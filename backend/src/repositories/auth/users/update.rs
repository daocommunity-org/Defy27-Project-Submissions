//! Updates an existing user row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::users;

/// Updates an existing user row.
pub async fn update_user<C: ConnectionTrait>(
    db: &C,
    model: users::ActiveModel,
) -> Result<users::Model, DbErr> {
    model.update(db).await
}
