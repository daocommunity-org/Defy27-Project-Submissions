//! Shared per-user rate-limit enforcement helper.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::errors::AppError;
use crate::middleware::auth::AuthContext;
use crate::middleware::rate_limit::apply_rate_limit_headers;
use crate::state::AppState;
use crate::utils::rate_limit::{RateLimitKey, RateLimitTier};

/// Enforces a per-`user_id` token-bucket check for `tier` and caches `auth` in request
/// extensions so downstream handlers avoid redundant DB lookups.
pub async fn enforce_user_rate_limit(
    state: AppState,
    auth: AuthContext,
    tier: RateLimitTier,
    mut req: Request,
    next: Next,
) -> Response {
    let key = RateLimitKey::User {
        tier,
        user_id: auth.user.id,
    };
    let decision = state.rate_limiter.check(key);
    if !decision.allowed {
        let mut response = AppError::RateLimited(format!(
            "rate limit exceeded for tier {tier:?}; retry in {}s",
            decision.retry_after_secs.max(1)
        ))
        .into_response();
        apply_rate_limit_headers(response.headers_mut(), &decision);
        return response;
    }

    req.extensions_mut().insert(auth);
    let mut response = next.run(req).await;
    apply_rate_limit_headers(response.headers_mut(), &decision);
    response
}
