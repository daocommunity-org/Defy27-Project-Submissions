# HTTP Middleware (`src/middleware/http/`)

Global `tower::ServiceBuilder` + `tower-http` middleware stack, request ID sanitization, and environment-aware error response formatting.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`apply_layers.rs`](./apply_layers.rs) | `apply_http_layers`, `apply_http_layers_with_body_limit` | Applies `sanitize_request_id`, `SetRequestIdLayer`/`PropagateRequestIdLayer`, security headers, strict `CorsLayer` (exposing rate-limit & export headers), `format_error_response`, `load_shed_middleware`, 30s `TimeoutLayer`, and outer `RequestBodyLimitLayer` (`1 MiB` standard, `52 MiB` when composing `/api/v1/media`) |
| [`body_limits.rs`](./body_limits.rs) | `MAX_VIDEO_UPLOAD_BODY_BYTES`, `MAX_IMAGE_UPLOAD_BODY_BYTES`, `MAX_GLOBAL_BODY_BYTES`, `MAX_BULK_IMPORT_BODY_BYTES`, `MAX_EVENT_BODY_BYTES`, `MAX_JSON_BODY_BYTES`, `MAX_EMPTY_POST_BODY_BYTES` | Named per-route body size limits (`52 MiB`, `6 MiB`, `1 MiB`, `512 KiB`, `256 KiB`, `64 KiB`, `4 KiB`) |
| [`error_response.rs`](./error_response.rs) | `format_error_response` | Uses shared `ErrorEnvelope`/`ErrorBody`, attaches `requestId`, switches safe vs diagnostic messages by `APP_ENV`, and normalizes bare `404`/`405`/`408`/`413` responses |
| [`load_shed.rs`](./load_shed.rs) | `load_shed_middleware` | Caps global in-flight requests (`MAX_IN_FLIGHT_REQUESTS`, skipping health probes) and returns `503` + `Retry-After: 1` when saturated |
| [`sanitize_request_id.rs`](./sanitize_request_id.rs) | `sanitize_request_id` | Keeps a single ASCII `[A-Za-z0-9-]` `x-request-id` (`<= 64` bytes) or strips it so a fresh UUID v4 is generated |
| [`shutdown_signal.rs`](./shutdown_signal.rs) | `shutdown_signal` | Graceful shutdown listener for `SIGINT` (`Ctrl+C`) and Unix `SIGTERM` |
