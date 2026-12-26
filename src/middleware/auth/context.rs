//! Session authentication extractor (`AuthContext`).

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use chrono::Utc;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::enums::PlatformRole;
use crate::models::{sessions, users};
use crate::repositories::auth as auth_repo;
use crate::state::AppState;
use crate::utils::auth::cookies::session_cookie_name;
use crate::utils::auth::crypto::sha256_bytes;

/// Authenticated user, active session, resolved platform role, and optional sponsor org ID extracted from the session cookie.
#[derive(Clone, Debug)]
pub struct AuthContext {
    /// Authenticated user record.
    pub user: users::Model,
    /// Active session record.
    pub session: sessions::Model,
    /// Resolved active platform role (`PARTICIPANT`, `SPONSOR`, `OC`, or `ADMIN`).
    pub role: PlatformRole,
    /// Linked sponsor organization ID when `role == PlatformRole::Sponsor`.
    pub sponsor_id: Option<Uuid>,
}

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Reuse context already verified by route middleware in the same request.
        if let Some(existing) = parts.extensions.get::<AuthContext>() {
            return Ok(existing.clone());
        }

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

        let user = auth_repo::find_user_by_id(&state.db, session.user_id)
            .await?
            .filter(|u| u.disabled_at.is_none())
            .ok_or(AppError::Unauthenticated)?;

        let (role, sponsor_id) = if session.admin_access == Some(true) {
            let _admin_row = auth_repo::find_active_admin_by_user_id(&state.db, user.id)
                .await?
                .ok_or(AppError::Unauthenticated)?;

            // Fail closed on ambiguous dual-role state (spec/01 §3.1).
            if auth_repo::find_active_allowlist_by_user_id(&state.db, user.id)
                .await?
                .is_some()
            {
                return Err(AppError::Unauthenticated);
            }

            (PlatformRole::Admin, None)
        } else if let Some(allowlist_id) = session.allowlist_id {
            let entry = auth_repo::find_active_allowlist_by_id(&state.db, allowlist_id)
                .await?
                .ok_or(AppError::Unauthenticated)?;

            if entry.user_id != Some(user.id) {
                return Err(AppError::Unauthenticated);
            }

            // Fail closed on ambiguous dual-role state (spec/01 §3.1).
            if auth_repo::find_active_admin_by_user_id(&state.db, user.id)
                .await?
                .is_some()
            {
                return Err(AppError::Unauthenticated);
            }

            // Sponsor accounts must remain linked to a sponsor organization.
            if entry.role == PlatformRole::Sponsor && entry.sponsor_id.is_none() {
                return Err(AppError::Unauthenticated);
            }

            (entry.role, entry.sponsor_id)
        } else {
            return Err(AppError::Unauthenticated);
        };

        Ok(Self {
            user,
            session,
            role,
            sponsor_id,
        })
    }
}
