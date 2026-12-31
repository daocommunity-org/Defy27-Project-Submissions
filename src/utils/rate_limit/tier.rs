//! Venue-safe rate-limit tiers and their default token-bucket policies.

use crate::utils::rate_limit::RateLimitPolicy;

/// Logical rate-limit tier assigned to a route group.
///
/// Authenticated tiers are keyed strictly by `user_id` so participants sharing a
/// venue Wi-Fi NAT IP never block each other. Unauthenticated tiers use generous
/// global circuit-breakers to shed volumetric floods before exhausting PostgreSQL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RateLimitTier {
    /// Authenticated `GET` endpoints (`120` burst, `300/min` sustained per user).
    AuthRead,
    /// Authenticated write endpoints (`40` burst, `120/min` sustained per user).
    AuthWrite,
    /// `POST /api/v1/teams/join` (`15` burst, `30/min` sustained per user).
    TeamJoin,
    /// `POST /api/v1/media/{images,videos}` (`15` burst, `30/min` sustained per user).
    MediaUpload,
    /// CSV export endpoints (`10` burst, `20/min` sustained per user).
    CsvExport,
    /// Google OAuth start (`150` burst, `400/min` sustained globally; isolated from callbacks).
    OAuthStartGlobal,
    /// Google OAuth callback (`200` burst, `600/min` sustained globally so in-flight logins complete).
    OAuthCallbackGlobal,
    /// Public read endpoints (`500` burst, `3,000/min` sustained globally).
    PublicGlobal,
}

impl RateLimitTier {
    /// Returns the default venue-safe [`RateLimitPolicy`] for this tier.
    pub const fn default_policy(self) -> RateLimitPolicy {
        match self {
            Self::AuthRead => RateLimitPolicy {
                burst: 120,
                refill_per_sec: 5.0,
            },
            Self::AuthWrite => RateLimitPolicy {
                burst: 40,
                refill_per_sec: 2.0,
            },
            Self::TeamJoin => RateLimitPolicy {
                burst: 15,
                refill_per_sec: 0.5,
            },
            Self::MediaUpload => RateLimitPolicy {
                burst: 15,
                refill_per_sec: 0.5,
            },
            Self::CsvExport => RateLimitPolicy {
                burst: 10,
                refill_per_sec: 1.0 / 3.0,
            },
            Self::OAuthStartGlobal => RateLimitPolicy {
                burst: 150,
                refill_per_sec: 400.0 / 60.0,
            },
            Self::OAuthCallbackGlobal => RateLimitPolicy {
                burst: 200,
                refill_per_sec: 10.0,
            },
            Self::PublicGlobal => RateLimitPolicy {
                burst: 500,
                refill_per_sec: 50.0,
            },
        }
    }
}
