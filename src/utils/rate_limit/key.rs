//! Rate-limit bucket key scoped by tier and either `user_id` or `global`.

use uuid::Uuid;

use crate::utils::rate_limit::RateLimitTier;

/// Identifies a token bucket in the in-memory [`crate::utils::rate_limit::RateLimiter`].
///
/// Never keyed by client IP, ensuring shared venue Wi-Fi users never collide and
/// spoofed IP headers cannot inflate memory usage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RateLimitKey {
    /// Per-user bucket for authenticated routes.
    User {
        /// Tier whose policy governs this bucket.
        tier: RateLimitTier,
        /// Authenticated user UUID.
        user_id: Uuid,
    },
    /// Process-wide circuit-breaker bucket for unauthenticated/public routes.
    Global {
        /// Tier whose policy governs this bucket.
        tier: RateLimitTier,
    },
}

impl RateLimitKey {
    /// Returns the [`RateLimitTier`] associated with this key.
    pub const fn tier(self) -> RateLimitTier {
        match self {
            Self::User { tier, .. } | Self::Global { tier } => tier,
        }
    }
}
