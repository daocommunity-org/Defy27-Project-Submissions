//! Service logic for revoking all active sessions of a user.

use chrono::Utc;
use sea_orm::DatabaseConnection;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::repositories::auth as auth_repo;

/// Revokes all active sessions belonging to `user_id`.
pub async fn logout_all_sessions(db: &DatabaseConnection, user_id: Uuid) -> AppResult<()> {
    auth_repo::revoke_all_user_sessions(db, user_id, Utc::now().fixed_offset()).await?;
    Ok(())
}
