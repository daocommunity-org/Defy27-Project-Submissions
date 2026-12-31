//! Thread-safe in-memory token-bucket rate limiter with bounded memory.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::utils::rate_limit::{RateLimitDecision, RateLimitKey, RateLimitPolicy, RateLimitTier};

/// Hard cap on tracked buckets to guarantee bounded RAM under all traffic patterns.
const MAX_TRACKED_BUCKETS: usize = 4_096;

#[derive(Clone, Copy, Debug)]
struct BucketState {
    tokens: f64,
    last_refill: Instant,
}

/// Process-local, bounded-memory token-bucket rate limiter.
///
/// Uses a `std::sync::Mutex` strictly for fast floating-point arithmetic and never
/// holds the lock across an `.await` boundary.
#[derive(Clone, Debug)]
pub struct RateLimiter {
    enabled: bool,
    overrides: Arc<HashMap<RateLimitTier, RateLimitPolicy>>,
    buckets: Arc<Mutex<HashMap<RateLimitKey, BucketState>>>,
}

impl RateLimiter {
    /// Creates a new [`RateLimiter`] using the default policies for every [`RateLimitTier`].
    pub fn new(enabled: bool) -> Self {
        Self::with_overrides(enabled, HashMap::new())
    }

    /// Creates a new [`RateLimiter`] with explicit per-tier policy overrides (useful for tests).
    pub fn with_overrides(
        enabled: bool,
        overrides: HashMap<RateLimitTier, RateLimitPolicy>,
    ) -> Self {
        Self {
            enabled,
            overrides: Arc::new(overrides),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Evaluates and consumes one token for `key` if available.
    pub fn check(&self, key: RateLimitKey) -> RateLimitDecision {
        let policy = self.policy_for(key.tier());
        let burst_f = f64::from(policy.burst);

        if !self.enabled {
            return RateLimitDecision {
                allowed: true,
                limit: policy.burst,
                remaining: policy.burst,
                retry_after_secs: 0,
                reset_after_secs: 0,
            };
        }

        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap_or_else(|err| err.into_inner());

        if !map.contains_key(&key) && map.len() >= MAX_TRACKED_BUCKETS {
            map.retain(|existing_key, state| {
                let p = self.policy_for(existing_key.tier());
                let elapsed = now
                    .saturating_duration_since(state.last_refill)
                    .as_secs_f64();
                let refilled = state.tokens + elapsed * p.refill_per_sec;
                refilled < f64::from(p.burst)
            });
            if map.len() >= MAX_TRACKED_BUCKETS {
                // Fail open rather than growing RAM unbounded.
                return RateLimitDecision {
                    allowed: true,
                    limit: policy.burst,
                    remaining: policy.burst,
                    retry_after_secs: 0,
                    reset_after_secs: 0,
                };
            }
        }

        let entry = map.entry(key).or_insert(BucketState {
            tokens: burst_f,
            last_refill: now,
        });

        let elapsed = now
            .saturating_duration_since(entry.last_refill)
            .as_secs_f64();
        let refilled = (entry.tokens + elapsed * policy.refill_per_sec).min(burst_f);
        entry.last_refill = now;

        if refilled >= 1.0 {
            let next_tokens = refilled - 1.0;
            entry.tokens = next_tokens;
            let remaining = next_tokens.floor() as u32;
            let reset_after_secs = if policy.refill_per_sec > 0.0 && next_tokens < burst_f {
                ((burst_f - next_tokens) / policy.refill_per_sec).ceil() as u64
            } else {
                0
            };

            RateLimitDecision {
                allowed: true,
                limit: policy.burst,
                remaining,
                retry_after_secs: 0,
                reset_after_secs,
            }
        } else {
            entry.tokens = refilled;
            let retry_after_secs = if policy.refill_per_sec > 0.0 {
                ((1.0 - refilled) / policy.refill_per_sec).ceil().max(1.0) as u64
            } else {
                1
            };
            let reset_after_secs = if policy.refill_per_sec > 0.0 {
                ((burst_f - refilled) / policy.refill_per_sec)
                    .ceil()
                    .max(1.0) as u64
            } else {
                1
            };

            RateLimitDecision {
                allowed: false,
                limit: policy.burst,
                remaining: 0,
                retry_after_secs,
                reset_after_secs,
            }
        }
    }

    fn policy_for(&self, tier: RateLimitTier) -> RateLimitPolicy {
        self.overrides
            .get(&tier)
            .copied()
            .unwrap_or_else(|| tier.default_policy())
    }
}
