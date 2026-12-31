//! Thread-safe in-memory token-bucket rate limiter with bounded memory.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::utils::rate_limit::{RateLimitDecision, RateLimitKey, RateLimitPolicy, RateLimitTier};

/// Hard cap on tracked buckets to guarantee bounded RAM under all traffic patterns.
const MAX_TRACKED_BUCKETS: usize = 16_384;

/// Minimum interval between full O(N) idle-bucket eviction sweeps when saturated.
const EVICTION_SWEEP_COOLDOWN: Duration = Duration::from_secs(1);

/// Upper cap (1 day) for emitted `Retry-After` / `X-RateLimit-Reset` seconds.
const MAX_HEADER_SECS: f64 = 86_400.0;

#[derive(Clone, Copy, Debug)]
struct BucketState {
    tokens: f64,
    last_refill: Instant,
}

#[derive(Debug)]
struct LimiterState {
    buckets: HashMap<RateLimitKey, BucketState>,
    last_eviction_sweep: Option<Instant>,
}

/// Process-local, bounded-memory token-bucket rate limiter.
///
/// Uses a `std::sync::Mutex` strictly for fast floating-point arithmetic and never
/// holds the lock across an `.await` boundary.
#[derive(Clone, Debug)]
pub struct RateLimiter {
    enabled: bool,
    overrides: Arc<HashMap<RateLimitTier, RateLimitPolicy>>,
    state: Arc<Mutex<LimiterState>>,
}

impl RateLimiter {
    /// Creates a new [`RateLimiter`] using the default policies for every [`RateLimitTier`].
    pub fn new(enabled: bool) -> Self {
        Self::with_overrides(enabled, HashMap::new())
    }

    /// Creates a new [`RateLimiter`] with explicit per-tier policy overrides (useful for tests).
    ///
    /// # Panics
    /// Panics if any override specifies a non-finite or negative `refill_per_sec`.
    pub fn with_overrides(
        enabled: bool,
        overrides: HashMap<RateLimitTier, RateLimitPolicy>,
    ) -> Self {
        for (tier, policy) in &overrides {
            assert!(
                policy.refill_per_sec.is_finite() && policy.refill_per_sec >= 0.0,
                "invalid refill_per_sec for tier {tier:?}: must be finite and >= 0.0"
            );
        }
        Self {
            enabled,
            overrides: Arc::new(overrides),
            state: Arc::new(Mutex::new(LimiterState {
                buckets: HashMap::new(),
                last_eviction_sweep: None,
            })),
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
        let mut guard = self.state.lock().unwrap_or_else(|err| err.into_inner());

        if !guard.buckets.contains_key(&key) && guard.buckets.len() >= MAX_TRACKED_BUCKETS {
            let can_sweep = guard
                .last_eviction_sweep
                .is_none_or(|last| now.saturating_duration_since(last) >= EVICTION_SWEEP_COOLDOWN);
            if can_sweep {
                guard.last_eviction_sweep = Some(now);
                guard.buckets.retain(|existing_key, state| {
                    let p = self.policy_for(existing_key.tier());
                    let elapsed = now
                        .saturating_duration_since(state.last_refill)
                        .as_secs_f64();
                    let refilled = state.tokens + elapsed * p.refill_per_sec;
                    refilled < f64::from(p.burst)
                });
            }
            if guard.buckets.len() >= MAX_TRACKED_BUCKETS {
                // Fail open rather than growing RAM unbounded or stalling under mutex sweeps.
                return RateLimitDecision {
                    allowed: true,
                    limit: policy.burst,
                    remaining: policy.burst,
                    retry_after_secs: 0,
                    reset_after_secs: 0,
                };
            }
        }

        let entry = guard.buckets.entry(key).or_insert(BucketState {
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
                ((burst_f - next_tokens) / policy.refill_per_sec)
                    .ceil()
                    .clamp(1.0, MAX_HEADER_SECS) as u64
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
                ((1.0 - refilled) / policy.refill_per_sec)
                    .ceil()
                    .clamp(1.0, MAX_HEADER_SECS) as u64
            } else {
                1
            };
            let reset_after_secs = if policy.refill_per_sec > 0.0 {
                ((burst_f - refilled) / policy.refill_per_sec)
                    .ceil()
                    .clamp(1.0, MAX_HEADER_SECS) as u64
            } else {
                1
            }
            .max(retry_after_secs);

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
