//! Token-bucket capacity and refill rate for a rate-limit tier.

/// Defines the burst capacity and steady refill rate of a token bucket.
#[derive(Clone, Copy, Debug)]
pub struct RateLimitPolicy {
    /// Maximum number of requests allowed in a single burst (bucket capacity).
    pub burst: u32,
    /// Number of tokens added to the bucket per second.
    pub refill_per_sec: f64,
}
