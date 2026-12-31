//! Global circuit-breaker rate-limit middleware for public read routes.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::rate_limit::enforce_global_rate_limit;
use crate::state::AppState;
use crate::utils::rate_limit::RateLimitTier;

/// Applies [`RateLimitTier::PublicGlobal`] across public read routes.
pub async fn rate_limit_public_global(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    enforce_global_rate_limit(state, RateLimitTier::PublicGlobal, req, next).await
}
