//! Inserts a new user row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::users;

/// Inserts a new user row.
pub async fn insert_user<C: ConnectionTrait>(
    db: &C,
    model: users::ActiveModel,
) -> Result<users::Model, DbErr> {
    model.insert(db).await
}
