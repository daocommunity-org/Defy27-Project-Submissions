# Auth Middleware (`src/middleware/auth/`)

Session authentication and CSRF/Origin verification modules re-exported from [`mod.rs`](./mod.rs).

| File | Item | Responsibility |
| :--- | :--- | :--- |
| [`context.rs`](./context.rs) | `AuthContext` | `FromRequestParts<AppState>` validating session cookie, `users.disabled_at IS NULL`, and active allowlist role (`401 UNAUTHENTICATED`) |
| [`csrf.rs`](./csrf.rs) | `verify_csrf_and_origin` | Validates `Origin`/`Referer` and `X-CSRF-Token` (`403 CSRF_INVALID`) |
