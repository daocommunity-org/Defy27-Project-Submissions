//! CSRF token rotation handler (`GET /api/v1/auth/csrf`).

use axum::Json;
use axum::extract::State;
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;

use crate::dto::v1::auth::CsrfResponse;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::services::v1::auth as auth_service;
use crate::state::AppState;

/// Atomically rotates the active session's CSRF token and returns the new token.
pub async fn csrf_handler(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    let csrf_token = auth_service::rotate_csrf(&state.db, auth.session).await?;

    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    Ok((StatusCode::OK, headers, Json(CsrfResponse { csrf_token })))
}
