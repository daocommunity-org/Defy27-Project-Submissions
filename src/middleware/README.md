# Middleware (`src/middleware/`)

Axum/Tower middleware stack, request extractors, and security guards.

## Subfolders & Files

- [`mod.rs`](./mod.rs) — Exports `auth`, `error_response`, `http_layers`, and `validate`.
- [`auth/`](./auth/README.md) — `AuthContext` session extractor (cached in request extensions, dual-role fail-closed), `verify_csrf_and_origin`, and `require_csrf_middleware`.
- [`http_layers.rs`](./http_layers.rs) — `apply_http_layers(router, state)` composing `tower::ServiceBuilder` + `tower-http` layers (`SetRequestIdLayer`/`PropagateRequestIdLayer`, security headers `nosniff`/`DENY`/`no-referrer`, strict `CorsLayer` for `FRONTEND_ORIGIN`, 30s `TimeoutLayer`, 1 MiB `RequestBodyLimitLayer`, and `format_error_response`).
- [`error_response.rs`](./error_response.rs) — `format_error_response` middleware attaching `requestId` and switching between generic production messages (`APP_ENV=production`) and diagnostic messages (`APP_ENV=development`).
- [`validate.rs`](./validate.rs) — `ValidatedJson<T>` (`FromRequest<S, Rejection = AppError>`): deserializes JSON (`400 BAD_REQUEST`) and recursively collects `validator` field, struct, and list errors (`422 VALIDATION_FAILED`).
