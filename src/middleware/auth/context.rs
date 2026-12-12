//! Session authentication extractor (`AuthContext`).

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

use crate::errors::AppError;
use crate::models::enums::PlatformRole;
use crate::models::{admin_login_allowlist, allowlist, sessions, users};
use crate::repositories::auth as auth_repo;
use crate::state::AppState;
use crate::utils::auth::cookies::session_cookie_name;
use crate::utils::auth::crypto::sha256_bytes;

/// Authenticated user, active session, and resolved platform role extracted from the session cookie.
#[derive(Clone, Debug)]
pub struct AuthContext {
    /// Authenticated user record.
    pub user: users::Model,
    /// Active session record.
    pub session: sessions::Model,
    /// Resolved active platform role (`PARTICIPANT`, `SPONSOR`, `OC`, or `ADMIN`).
    pub role: PlatformRole,
}

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Unauthenticated)?;

        let cookie_name = session_cookie_name(state.config.cookie_secure);
        let raw_token = jar
            .get(cookie_name)
            .map(|c| c.value().to_string())
            .filter(|v| !v.is_empty())
            .ok_or(AppError::Unauthenticated)?;

        let token_hash = sha256_bytes(&raw_token);
        let now = Utc::now().fixed_offset();

        let session = auth_repo::find_active_session_by_hash(&state.db, token_hash, now)
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let user = users::Entity::find_by_id(session.user_id)
            .filter(users::Column::DisabledAt.is_null())
            .one(&state.db)
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let role = if session.admin_access == Some(true) {
            let admin_row = admin_login_allowlist::Entity::find_by_id(true)
                .filter(admin_login_allowlist::Column::RevokedAt.is_null())
                .one(&state.db)
                .await?
                .ok_or(AppError::Unauthenticated)?;

            if admin_row.user_id != Some(user.id) {
                return Err(AppError::Unauthenticated);
            }
            PlatformRole::Admin
        } else if let Some(allowlist_id) = session.allowlist_id {
            let entry = allowlist::Entity::find_by_id(allowlist_id)
                .filter(allowlist::Column::RevokedAt.is_null())
                .one(&state.db)
                .await?
                .ok_or(AppError::Unauthenticated)?;

            if entry.user_id != Some(user.id) {
                return Err(AppError::Unauthenticated);
            }
            entry.role
        } else {
            return Err(AppError::Unauthenticated);
        };

        Ok(Self {
            user,
            session,
            role,
        })
    }
}
