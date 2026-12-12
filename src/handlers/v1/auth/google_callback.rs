//! Google OAuth 2.0 / OIDC callback handler (`GET /api/v1/auth/google/callback`).

use axum::extract::{Query, State};
use axum::http::header::{CACHE_CONTROL, LOCATION};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum_extra::extract::cookie::CookieJar;

use crate::dto::v1::auth::GoogleCallbackQuery;
use crate::models::enums::PlatformRole;
use crate::services::auth::{self as auth_service, GoogleCallbackOutcome};
use crate::state::AppState;
use crate::utils::auth::cookies::{build_cookie, oauth_bind_cookie_name, session_cookie_name};

fn redirect_with_clear_bind(
    state: &AppState,
    jar: CookieJar,
    location: String,
) -> impl IntoResponse {
    let clear_bind = build_cookie(
        oauth_bind_cookie_name(state.config.cookie_secure),
        "",
        0,
        state.config.cookie_secure,
    );
    let jar = jar.add(clear_bind);

    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Ok(loc) = HeaderValue::from_str(&location) {
        headers.insert(LOCATION, loc);
    }

    (StatusCode::SEE_OTHER, jar, headers)
}

fn dashboard_path(role: PlatformRole) -> &'static str {
    match role {
        PlatformRole::Admin => "/admin",
        PlatformRole::Oc => "/oc",
        PlatformRole::Sponsor => "/sponsor",
        PlatformRole::Participant => "/participant",
    }
}

/// Handles Google's OAuth callback, enforces the persisted allowlist, binds user identity, and issues a session.
pub async fn google_callback_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(query): Query<GoogleCallbackQuery>,
) -> impl IntoResponse {
    let login_err = |code: &str| format!("{}/login?error={}", state.config.frontend_origin, code);

    if query.error.is_some() {
        return redirect_with_clear_bind(&state, jar, login_err("ACCESS_DENIED")).into_response();
    }

    let (Some(code), Some(oauth_state)) = (query.code, query.state) else {
        return redirect_with_clear_bind(&state, jar, login_err("LOGIN_FAILED")).into_response();
    };

    let bind_cookie_name = oauth_bind_cookie_name(state.config.cookie_secure);
    let Some(browser_binding) = jar
        .get(bind_cookie_name)
        .map(|c| c.value().to_string())
        .filter(|v| !v.is_empty())
    else {
        return redirect_with_clear_bind(&state, jar, login_err("LOGIN_FAILED")).into_response();
    };

    match auth_service::complete_google_callback(
        &state.db,
        &state.config,
        &code,
        &oauth_state,
        &browser_binding,
    )
    .await
    {
        GoogleCallbackOutcome::Authorized {
            role,
            session_token,
        } => {
            let clear_bind = build_cookie(bind_cookie_name, "", 0, state.config.cookie_secure);
            let session_cookie = build_cookie(
                session_cookie_name(state.config.cookie_secure),
                &session_token,
                86_400,
                state.config.cookie_secure,
            );
            let jar = jar.add(clear_bind).add(session_cookie);

            let dest = format!("{}{}", state.config.frontend_origin, dashboard_path(role));
            let mut headers = HeaderMap::new();
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
            if let Ok(loc) = HeaderValue::from_str(&dest) {
                headers.insert(LOCATION, loc);
            }

            (StatusCode::SEE_OTHER, jar, headers).into_response()
        }
        GoogleCallbackOutcome::Denied(err_code) => {
            redirect_with_clear_bind(&state, jar, login_err(err_code)).into_response()
        }
    }
}
