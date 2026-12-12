//! Service logic for single-session logout.

use chrono::Utc;
use sea_orm::DatabaseConnection;

use crate::errors::AppResult;
use crate::models::sessions;
use crate::repositories::auth as auth_repo;

/// Revokes a single active session.
pub async fn logout_session(db: &DatabaseConnection, session: sessions::Model) -> AppResult<()> {
    auth_repo::revoke_session(db, session, Utc::now().fixed_offset()).await?;
    Ok(())
}
