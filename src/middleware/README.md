# Middleware (`src/middleware/`)

Axum/Tower middleware stack, request extractors, and security guards.

## Subfolders & Files

- [`mod.rs`](./mod.rs) — Exports `auth`, `error_response`, `http_layers`, `sanitize_request_id`, and `validate`.
- [`auth/`](./auth/README.md) — `AuthContext` session extractor (cached in request extensions, dual-role fail-closed), `verify_csrf_and_origin`, and `require_csrf_middleware`.
- [`http_layers.rs`](./http_layers.rs) — `apply_http_layers(router, state)` composing `tower::ServiceBuilder` + `tower-http` layers (`sanitize_request_id`, `SetRequestIdLayer`/`PropagateRequestIdLayer`, security headers `nosniff`/`DENY`/`no-referrer`, strict `CorsLayer` for `FRONTEND_ORIGIN`, `format_error_response`, 30s `TimeoutLayer`, and 1 MiB `RequestBodyLimitLayer`).
- [`sanitize_request_id.rs`](./sanitize_request_id.rs) — Validates incoming `x-request-id` (single ASCII `[A-Za-z0-9-]` value, `<= 64` bytes) or strips untrusted/duplicate headers so `SetRequestIdLayer` assigns a fresh UUID v4.
- [`error_response.rs`](./error_response.rs) — `format_error_response` middleware attaching `requestId`, switching between generic production messages (`APP_ENV=production`) and diagnostic messages (`APP_ENV=development`), and normalizing bare `404`/`405`/`408`/`413` responses to the JSON error envelope.
- [`validate.rs`](./validate.rs) — `ValidatedJson<T>` (`FromRequest<S, Rejection = AppError>`): deserializes JSON (`400 BAD_REQUEST`, or `413 PAYLOAD_TOO_LARGE` on streaming length-limit rejections) and recursively collects `validator` field, struct, and list errors (`422 VALIDATION_FAILED`).
