//! Global circuit-breaker rate-limit middleware for Google OAuth callback (`GET /auth/google/callback`).

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::rate_limit::enforce_global_rate_limit;
use crate::state::AppState;
use crate::utils::rate_limit::RateLimitTier;

/// Applies [`RateLimitTier::OAuthCallbackGlobal`] so in-flight callbacks remain isolated from start floods.
pub async fn rate_limit_oauth_callback_global(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    enforce_global_rate_limit(state, RateLimitTier::OAuthCallbackGlobal, req, next).await
}
