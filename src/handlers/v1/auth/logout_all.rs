//! Global session logout handler (`POST /api/v1/auth/logout-all`).

use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum_extra::extract::cookie::CookieJar;

use crate::errors::AppResult;
use crate::middleware::auth::{AuthContext, verify_csrf_and_origin};
use crate::services::auth as auth_service;
use crate::state::AppState;
use crate::utils::auth::cookies::{build_cookie, session_cookie_name};

/// Revokes all active sessions for the current user and clears the session cookie.
pub async fn logout_all_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    headers: HeaderMap,
    jar: CookieJar,
) -> AppResult<impl IntoResponse> {
    verify_csrf_and_origin(&headers, &state, &auth.session)?;
    auth_service::logout_all_sessions(&state.db, auth.user.id).await?;

    let clear_session = build_cookie(
        session_cookie_name(state.config.cookie_secure),
        "",
        0,
        state.config.cookie_secure,
    );
    let jar = jar.add(clear_session);

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    Ok((StatusCode::NO_CONTENT, jar, resp_headers))
}
