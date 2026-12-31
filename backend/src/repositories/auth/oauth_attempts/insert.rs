//! Inserts a new `oauth_login_attempts` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::oauth_login_attempts;

/// Persists a new OAuth login attempt row.
pub async fn insert_oauth_attempt<C: ConnectionTrait>(
    db: &C,
    model: oauth_login_attempts::ActiveModel,
) -> Result<oauth_login_attempts::Model, DbErr> {
    model.insert(db).await
}
