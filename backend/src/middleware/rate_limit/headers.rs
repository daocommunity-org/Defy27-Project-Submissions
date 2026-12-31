//! Helper attaching standard rate-limit headers (`X-RateLimit-*` and `Retry-After`).

use axum::http::{HeaderMap, HeaderName, HeaderValue};

use crate::utils::rate_limit::RateLimitDecision;

const X_RATELIMIT_LIMIT: HeaderName = HeaderName::from_static("x-ratelimit-limit");
const X_RATELIMIT_REMAINING: HeaderName = HeaderName::from_static("x-ratelimit-remaining");
const X_RATELIMIT_RESET: HeaderName = HeaderName::from_static("x-ratelimit-reset");
const RETRY_AFTER: HeaderName = HeaderName::from_static("retry-after");

/// Writes `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, and
/// (when rejected) `Retry-After` onto `headers`.
pub fn apply_rate_limit_headers(headers: &mut HeaderMap, decision: &RateLimitDecision) {
    if let Ok(v) = HeaderValue::from_str(&decision.limit.to_string()) {
        headers.insert(X_RATELIMIT_LIMIT, v);
    }
    if let Ok(v) = HeaderValue::from_str(&decision.remaining.to_string()) {
        headers.insert(X_RATELIMIT_REMAINING, v);
    }
    if let Ok(v) = HeaderValue::from_str(&decision.reset_after_secs.to_string()) {
        headers.insert(X_RATELIMIT_RESET, v);
    }
    if !decision.allowed
        && let Ok(v) = HeaderValue::from_str(&decision.retry_after_secs.max(1).to_string())
    {
        headers.insert(RETRY_AFTER, v);
    }
}
