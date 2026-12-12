//! Service logic for CSRF token rotation.

use sea_orm::DatabaseConnection;

use crate::errors::AppResult;
use crate::models::sessions;
use crate::repositories::auth as auth_repo;
use crate::utils::auth::crypto::{random_token, sha256_bytes};

/// Rotates the active session's CSRF token and returns the plaintext token.
pub async fn rotate_csrf(db: &DatabaseConnection, session: sessions::Model) -> AppResult<String> {
    let new_csrf = random_token(32);
    auth_repo::update_session_csrf(db, session, sha256_bytes(&new_csrf)).await?;
    Ok(new_csrf)
}
