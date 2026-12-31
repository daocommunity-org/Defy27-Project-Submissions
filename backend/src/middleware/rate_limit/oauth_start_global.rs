//! Global circuit-breaker rate-limit middleware for Google OAuth start (`GET /auth/google/start`).

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::rate_limit::enforce_global_rate_limit;
use crate::state::AppState;
use crate::utils::rate_limit::RateLimitTier;

/// Applies [`RateLimitTier::OAuthStartGlobal`] to OAuth initiation requests.
pub async fn rate_limit_oauth_start_global(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    enforce_global_rate_limit(state, RateLimitTier::OAuthStartGlobal, req, next).await
}
