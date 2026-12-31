# Auth Middleware (`src/middleware/auth/`)

Session authentication, route-level CSRF enforcement, and Origin/Referer verification re-exported from [`mod.rs`](./mod.rs).

| File | Item | Responsibility |
| :--- | :--- | :--- |
| [`context.rs`](./context.rs) | `AuthContext` | `FromRequestParts<AppState>` reusing cached request-extension context if present, querying via `repositories::auth`, enforcing `users.disabled_at IS NULL`, active allowlist binding, and rejecting dual-role ambiguity (`401 UNAUTHENTICATED`) |
| [`csrf.rs`](./csrf.rs) | `verify_csrf_and_origin` | Rejects duplicate `Origin`/`Referer`/`X-CSRF-Token` headers, enforces exact `Origin` (or bounded `Referer` fallback), and compares CSRF token hashes in constant time with `subtle`-backed `ct_eq` (`403 CSRF_INVALID`) |
| [`require_csrf.rs`](./require_csrf.rs) | `require_csrf_middleware` | Axum route middleware extracting `AuthContext`, calling `verify_csrf_and_origin`, caching `AuthContext` in request extensions, and forwarding to the handler |
