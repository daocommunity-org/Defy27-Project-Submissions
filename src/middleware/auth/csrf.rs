//! CSRF token and `Origin`/`Referer` verification helper.

use axum::http::HeaderMap;

use crate::errors::{AppError, AppResult};
use crate::models::sessions;
use crate::state::AppState;
use crate::utils::auth::crypto::sha256_bytes;

/// Validates `X-CSRF-Token` against `session.csrf_hash` and checks `Origin`/`Referer` against `FRONTEND_ORIGIN`.
pub fn verify_csrf_and_origin(
    headers: &HeaderMap,
    state: &AppState,
    session: &sessions::Model,
) -> AppResult<()> {
    let origin = headers
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .or_else(|| headers.get("referer").and_then(|v| v.to_str().ok()))
        .ok_or_else(|| AppError::CsrfInvalid("Missing Origin or Referer header".to_string()))?;

    if !origin.starts_with(state.config.frontend_origin.as_str()) {
        return Err(AppError::CsrfInvalid(
            "Origin does not match trusted frontend origin".to_string(),
        ));
    }

    let csrf_token = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| AppError::CsrfInvalid("Missing X-CSRF-Token header".to_string()))?;

    if sha256_bytes(csrf_token) != session.csrf_hash {
        return Err(AppError::CsrfInvalid("Invalid X-CSRF-Token".to_string()));
    }

    Ok(())
}
