# Rate-Limit Utilities (`src/utils/rate_limit/`)

Bounded-memory, venue-Wi-Fi-safe token-bucket rate limiting primitives with zero external dependencies.

| File | Export | Description |
| :--- | :--- | :--- |
| [`policy.rs`](./policy.rs) | `RateLimitPolicy` | Burst capacity and per-second refill rate. |
| [`tier.rs`](./tier.rs) | `RateLimitTier` | Per-route tiers and default venue-safe policies (`AuthRead`, `AuthWrite`, `TeamJoin`, `MediaUpload`, `CsvExport`, `OAuthStartGlobal`, `OAuthCallbackGlobal`, `PublicGlobal`). |
| [`key.rs`](./key.rs) | `RateLimitKey` | Bucket key scoped strictly by `(tier, user_id)` or `(tier, global)` (never IP). |
| [`decision.rs`](./decision.rs) | `RateLimitDecision` | Check outcome (`allowed`, `limit`, `remaining`, `retry_after_secs`, `reset_after_secs`). |
| [`limiter.rs`](./limiter.rs) | `RateLimiter` | Thread-safe in-memory token bucket capped at `16,384` buckets with cooldown-gated idle eviction, policy validation, and fail-open overflow guard. |
