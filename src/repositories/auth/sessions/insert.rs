//! Inserts a new session row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::sessions;

/// Inserts a new session row.
pub async fn insert_session<C: ConnectionTrait>(
    db: &C,
    model: sessions::ActiveModel,
) -> Result<sessions::Model, DbErr> {
    model.insert(db).await
}
