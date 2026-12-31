//! Outcome of a single token-bucket rate-limit check.

/// Decision returned by [`crate::utils::rate_limit::RateLimiter::check`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RateLimitDecision {
    /// `true` when the request is allowed to proceed.
    pub allowed: bool,
    /// Configured burst limit for the bucket (`X-RateLimit-Limit`).
    pub limit: u32,
    /// Whole tokens remaining after this check (`X-RateLimit-Remaining`).
    pub remaining: u32,
    /// Seconds to wait before retrying (`Retry-After`, `0` when allowed).
    pub retry_after_secs: u64,
    /// Seconds until the bucket refills to full capacity (`X-RateLimit-Reset`).
    pub reset_after_secs: u64,
}
