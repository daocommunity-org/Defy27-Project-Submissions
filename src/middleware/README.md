# Middleware (`src/middleware/`)

Axum/Tower middleware, RBAC guards, and fail-closed request extractors.

## Subfolders

- [`mod.rs`](./mod.rs) — Lean exports (`auth`, `extractors`, `http`, `rbac`).
- [`http/`](./http/README.md) — `apply_http_layers`, `format_error_response`, `sanitize_request_id`.
- [`extractors/`](./extractors/README.md) — `ValidatedJson`, `ValidatedPath`, `ValidatedQuery`.
- [`auth/`](./auth/README.md) — `AuthContext`, `verify_csrf_and_origin`, `require_csrf_middleware`.
- [`rbac/`](./rbac/README.md) — `RolePolicy`, `check_roles`, `require_roles_middleware`, `require_admin_middleware`, `require_oc_or_admin_middleware`, `require_sponsor_middleware`, `require_participant_middleware`, and typed extractors.
