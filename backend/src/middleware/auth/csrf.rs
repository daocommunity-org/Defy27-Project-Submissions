//! CSRF token and `Origin`/`Referer` verification helper.

use axum::http::HeaderMap;

use crate::errors::{AppError, AppResult};
use crate::models::sessions;
use crate::state::AppState;
use crate::utils::auth::crypto::{ct_eq, sha256_bytes};

/// Validates `X-CSRF-Token` against `session.csrf_hash` in constant time, rejects duplicate
/// security headers, and enforces exact `Origin` (or bounded `Referer` fallback) against `FRONTEND_ORIGIN`.
pub fn verify_csrf_and_origin(
    headers: &HeaderMap,
    state: &AppState,
    session: &sessions::Model,
) -> AppResult<()> {
    if headers.get_all("origin").iter().count() > 1 {
        return Err(AppError::CsrfInvalid("Multiple Origin headers".to_string()));
    }
    if headers.get_all("referer").iter().count() > 1 {
        return Err(AppError::CsrfInvalid(
            "Multiple Referer headers".to_string(),
        ));
    }
    if headers.get_all("x-csrf-token").iter().count() > 1 {
        return Err(AppError::CsrfInvalid(
            "Multiple X-CSRF-Token headers".to_string(),
        ));
    }

    let trusted = state.config.frontend_origin.trim_end_matches('/');

    if let Some(origin_header) = headers.get("origin") {
        let origin = origin_header
            .to_str()
            .map_err(|_| AppError::CsrfInvalid("Invalid Origin header".to_string()))?;
        if origin != trusted {
            return Err(AppError::CsrfInvalid(
                "Origin does not match trusted frontend origin".to_string(),
            ));
        }
    } else if let Some(referer_header) = headers.get("referer") {
        let referer = referer_header
            .to_str()
            .map_err(|_| AppError::CsrfInvalid("Invalid Referer header".to_string()))?;
        let matches_trusted = referer == trusted
            || referer
                .strip_prefix(trusted)
                .is_some_and(|rest| rest.starts_with(['/', '?', '#']));
        if !matches_trusted {
            return Err(AppError::CsrfInvalid(
                "Referer does not match trusted frontend origin".to_string(),
            ));
        }
    } else {
        return Err(AppError::CsrfInvalid(
            "Missing Origin or Referer header".to_string(),
        ));
    }

    let csrf_token = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| AppError::CsrfInvalid("Missing X-CSRF-Token header".to_string()))?;

    if !ct_eq(&sha256_bytes(csrf_token), &session.csrf_hash) {
        return Err(AppError::CsrfInvalid("Invalid X-CSRF-Token".to_string()));
    }

    Ok(())
}
