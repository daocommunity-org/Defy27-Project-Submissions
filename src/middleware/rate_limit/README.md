# Rate-Limit Middleware (`src/middleware/rate_limit/`)

Venue-Wi-Fi-safe Axum middleware enforcing per-`user_id` and global circuit-breaker token-bucket limits.

| File | Export | Description |
| :--- | :--- | :--- |
| [`headers.rs`](./headers.rs) | `apply_rate_limit_headers` | Writes `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset`, and `Retry-After` (on `429`). |
| [`enforce_user.rs`](./enforce_user.rs) | `enforce_user_rate_limit` | Shared per-`user_id` enforcement helper reusing/caching `AuthContext`. |
| [`enforce_global.rs`](./enforce_global.rs) | `enforce_global_rate_limit` | Shared process-wide circuit-breaker helper (never IP-keyed). |
| [`auth_read.rs`](./auth_read.rs) | `rate_limit_auth_read` | Per-user `AuthRead` tier (`120` burst, `300/min`). |
| [`auth_write.rs`](./auth_write.rs) | `rate_limit_auth_write` | Per-user `AuthWrite` tier (`40` burst, `120/min`). |
| [`team_join.rs`](./team_join.rs) | `rate_limit_team_join` | Per-user `TeamJoin` tier (`15` burst, `30/min`). |
| [`media_upload.rs`](./media_upload.rs) | `rate_limit_media_upload` | Per-user `MediaUpload` tier (`15` burst, `30/min`). |
| [`csv_export.rs`](./csv_export.rs) | `rate_limit_csv_export` | Per-user `CsvExport` tier (`10` burst, `20/min`). |
| [`oauth_start_global.rs`](./oauth_start_global.rs) | `rate_limit_oauth_start_global` | Global `OAuthStartGlobal` circuit breaker (`150` burst, `400/min`). |
| [`oauth_callback_global.rs`](./oauth_callback_global.rs) | `rate_limit_oauth_callback_global` | Global `OAuthCallbackGlobal` circuit breaker (`200` burst, `600/min`). |
| [`public_global.rs`](./public_global.rs) | `rate_limit_public_global` | Global `PublicGlobal` circuit breaker (`500` burst, `3,000/min`). |
