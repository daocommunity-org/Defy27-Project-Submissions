//! Google OAuth 2.0 / OIDC callback handler (`GET /api/v1/auth/google/callback`).

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::http::header::{CACHE_CONTROL, LOCATION};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::CookieJar;

use crate::dto::v1::auth::GoogleCallbackQuery;
use crate::errors::{AppError, AppResult};
use crate::models::enums::PlatformRole;
use crate::services::v1::auth::{self as auth_service, GoogleCallbackOutcome};
use crate::state::AppState;
use crate::utils::auth::cookies::{build_cookie, oauth_bind_cookie_name, session_cookie_name};

fn build_redirect(location: &str) -> AppResult<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let loc = HeaderValue::from_str(location)
        .map_err(|e| AppError::Internal(format!("invalid redirect Location header: {e}")))?;
    headers.insert(LOCATION, loc);
    Ok(headers)
}

fn redirect_with_clear_bind(
    state: &AppState,
    jar: CookieJar,
    location: &str,
) -> AppResult<Response> {
    let headers = build_redirect(location)?;
    let clear_bind = build_cookie(
        oauth_bind_cookie_name(state.config.cookie_secure),
        "",
        0,
        state.config.cookie_secure,
    );
    let jar = jar.add(clear_bind);

    Ok((StatusCode::SEE_OTHER, jar, headers).into_response())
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
    query: Result<Query<GoogleCallbackQuery>, QueryRejection>,
) -> AppResult<Response> {
    let origin = state.config.frontend_origin.trim_end_matches('/');
    let login_err = |code: &str| format!("{origin}/login?error={code}");

    let Ok(Query(query)) = query else {
        return redirect_with_clear_bind(&state, jar, &login_err("LOGIN_FAILED"));
    };

    if query.error.is_some() {
        return redirect_with_clear_bind(&state, jar, &login_err("ACCESS_DENIED"));
    }

    let (Some(code), Some(oauth_state)) = (query.code, query.state) else {
        return redirect_with_clear_bind(&state, jar, &login_err("LOGIN_FAILED"));
    };

    if code.is_empty() || code.len() > 2048 || oauth_state.is_empty() || oauth_state.len() > 512 {
        return redirect_with_clear_bind(&state, jar, &login_err("LOGIN_FAILED"));
    }

    let bind_cookie_name = oauth_bind_cookie_name(state.config.cookie_secure);
    let Some(browser_binding) = jar
        .get(bind_cookie_name)
        .map(|c| c.value().to_string())
        .filter(|v| !v.is_empty())
    else {
        return redirect_with_clear_bind(&state, jar, &login_err("LOGIN_FAILED"));
    };

    match auth_service::complete_google_callback(&state, &code, &oauth_state, &browser_binding)
        .await
    {
        GoogleCallbackOutcome::Authorized {
            role,
            session_token,
        } => {
            let dest = format!("{origin}{}", dashboard_path(role));
            let headers = build_redirect(&dest)?;
            let clear_bind = build_cookie(bind_cookie_name, "", 0, state.config.cookie_secure);
            let session_cookie = build_cookie(
                session_cookie_name(state.config.cookie_secure),
                &session_token,
                86_400,
                state.config.cookie_secure,
            );
            let jar = jar.add(clear_bind).add(session_cookie);

            Ok((StatusCode::SEE_OTHER, jar, headers).into_response())
        }
        GoogleCallbackOutcome::Denied(err_code) => {
            redirect_with_clear_bind(&state, jar, &login_err(err_code))
        }
    }
}
