//! Shared global circuit-breaker rate-limit enforcement helper.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::errors::AppError;
use crate::middleware::rate_limit::apply_rate_limit_headers;
use crate::state::AppState;
use crate::utils::rate_limit::{RateLimitKey, RateLimitTier};

/// Enforces a process-wide circuit-breaker token-bucket check for `tier` (no IP keying).
pub async fn enforce_global_rate_limit(
    state: AppState,
    tier: RateLimitTier,
    req: Request,
    next: Next,
) -> Response {
    let decision = state.rate_limiter.check(RateLimitKey::Global { tier });
    if !decision.allowed {
        let mut response = AppError::RateLimited(format!(
            "global rate limit exceeded for tier {tier:?}; retry in {}s",
            decision.retry_after_secs.max(1)
        ))
        .into_response();
        apply_rate_limit_headers(response.headers_mut(), &decision);
        return response;
    }

    let mut response = next.run(req).await;
    apply_rate_limit_headers(response.headers_mut(), &decision);
    response
}
