//! Global circuit-breaker rate-limit middleware for Google OAuth routes.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::rate_limit::enforce_global_rate_limit;
use crate::state::AppState;
use crate::utils::rate_limit::RateLimitTier;

/// Applies [`RateLimitTier::OAuthGlobal`] across unauthenticated OAuth start/callback routes.
pub async fn rate_limit_oauth_global(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    enforce_global_rate_limit(state, RateLimitTier::OAuthGlobal, req, next).await
}
