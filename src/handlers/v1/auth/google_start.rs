//! Google OAuth 2.0 / OIDC login initiation handler (`GET /api/v1/auth/google/start`).

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, LOCATION};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum_extra::extract::cookie::CookieJar;

use crate::errors::{AppError, AppResult};
use crate::services::auth as auth_service;
use crate::state::AppState;
use crate::utils::auth::cookies::{build_cookie, oauth_bind_cookie_name};

/// Initiates Google OIDC login with PKCE, `state`, `nonce`, and a browser-binding cookie.
pub async fn google_start_handler(
    State(state): State<AppState>,
    jar: CookieJar,
) -> AppResult<impl IntoResponse> {
    let start = auth_service::start_google_login(&state.db, &state.config).await?;

    let bind_cookie = build_cookie(
        oauth_bind_cookie_name(state.config.cookie_secure),
        &start.browser_binding,
        600,
        state.config.cookie_secure,
    );
    let jar = jar.add(bind_cookie);

    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let loc = HeaderValue::from_str(&start.auth_url)
        .map_err(|e| AppError::Internal(format!("invalid redirect header: {e}")))?;
    headers.insert(LOCATION, loc);

    Ok((StatusCode::FOUND, jar, headers))
}
