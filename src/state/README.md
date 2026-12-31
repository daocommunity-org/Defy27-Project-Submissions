# State (`src/state/`)

Shared application state passed to Axum handlers and middleware via `axum::extract::State`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`app_state.rs`](./app_state.rs) | `AppState` | Holds SeaORM `DatabaseConnection`, `Config`, SSRF-safe OIDC HTTP client, optional `StorageClient` (S3/R2), `RateLimiter`, global `in_flight_semaphore` (plus `with_rate_limiter` / `with_max_in_flight` test builders), and TTL-cached Google OIDC client with singleflight refresh mutex and 60s cooldown |
