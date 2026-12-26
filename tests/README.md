# Integration Tests (`tests/`)

Clean Cargo integration test suite covering error envelopes, payload validation, auth cryptography/CSRF checks, SeaORM repositories, and full Axum HTTP routes.

## Layout

| Path | Scope | Database Strategy |
| :--- | :--- | :--- |
| [`common/mod.rs`](./common/mod.rs) | Re-exports shared helpers (`config`, `db`, `http`, `fixtures`) | — |
| [`common/config.rs`](./common/config.rs) | `test_config()` builder reading `DATABASE_URL` | — |
| [`common/db.rs`](./common/db.rs) | `setup_test_db()` connecting & running `Migrator::up` once per binary | Shared connection |
| [`common/http.rs`](./common/http.rs) | `send(app, req)` (`tower::ServiceExt::oneshot`) and `parse_json(body)` | — |
| [`common/fixtures.rs`](./common/fixtures.rs) | `TestUserSession` (`create`, `add_session`, `cleanup`) | UUID-scoped rows with explicit teardown |
| [`errors_and_validation.rs`](./errors_and_validation.rs) | Fail-closed `AppError` envelopes, `APP_ENV` production vs development middleware formatting (incl. `ValidatedJson<T>` 400 redaction), `requestId`, `ValidatedJson<T>` (`200`, `400`, `422` recursive nested fields) | Shared connection for `AppState` |
| [`auth_utils.rs`](./auth_utils.rs) | `random_token`, `sha256_bytes`, AES-256-GCM PKCE round-trip/tampering, cookie flags, `HashedNonceVerifier`, `verify_csrf_and_origin` (incl. prefix-bypass attacks) | Shared connection for `AppState` |
| [`auth_repositories.rs`](./auth_repositories.rs) | `oauth_attempts`, `users`, `identities`, `allowlist` (mixed-case + atomic bind guards + dual-role detection), `admin_login_allowlist`, `sessions` | Rolled-back SeaORM transaction per test |
| [`api_routes.rs`](./api_routes.rs) | `/`, `/api/v1`, `/health`, `/api/v1/auth/{me,csrf,logout,logout-all,google/start,google/callback}` | `TestUserSession` + explicit cleanup |
| [`security_adversarial.rs`](./security_adversarial.rs) | `Config` `Debug` redaction, `subtle` `ct_eq`, `tower-http` security headers/`X-Request-Id` sanitization/CORS & preflight/413 body limit (incl. streaming `ValidatedJson`)/404 & 405 JSON envelopes, duplicate callback query params, prod vs dev CSRF error redaction, duplicate/non-UTF-8/spoofed header smuggling, cookie mismatch, cross-user allowlist mismatch, SQL injection payloads, mass assignment, `Cache-Control: no-store` | Rolled-back tx + `TestUserSession` cleanup |

## Running Tests

Ensure `DATABASE_URL` points to a running PostgreSQL instance (loaded from `.env` or environment):

```bash
cargo test --workspace --all-targets --all-features
```
