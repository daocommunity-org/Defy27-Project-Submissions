# Middleware (`src/middleware/`)

Axum/Tower middleware, RBAC guards, and fail-closed request extractors.

## Subfolders

- [`mod.rs`](./mod.rs) — Lean exports (`auth`, `extractors`, `http`, `rate_limit`, `rbac`).
- [`http/`](./http/README.md) — `apply_http_layers`, `format_error_response`, `load_shed_middleware`, `sanitize_request_id`, `shutdown_signal`.
- [`extractors/`](./extractors/README.md) — `ValidatedJson`, `ValidatedPath`, `ValidatedQuery`.
- [`auth/`](./auth/README.md) — `AuthContext`, `verify_csrf_and_origin`, `require_csrf_middleware`.
- [`rate_limit/`](./rate_limit/README.md) — Venue-safe in-memory per-`user_id` and global circuit-breaker rate-limit middleware.
- [`rbac/`](./rbac/README.md) — `RolePolicy`, `check_roles`, `require_roles_middleware`, `require_admin_middleware`, `require_oc_or_admin_middleware`, `require_sponsor_middleware`, `require_participant_middleware`, and typed extractors.
