# Integration Tests (`tests/`)

Clean Cargo integration test suite covering error envelopes, payload validation, auth cryptography/CSRF checks, SeaORM repositories, and full Axum HTTP routes.

## Layout

| Path | Scope | Database Strategy |
| :--- | :--- | :--- |
| [`common/mod.rs`](./common/mod.rs) | Re-exports shared helpers (`config`, `db`, `http`, `fixtures`) | — |
| [`common/config.rs`](./common/config.rs) | `test_config()` builder reading `DATABASE_URL` | — |
| [`common/db.rs`](./common/db.rs) | `setup_test_db()` connecting & running `Migrator::up` once per binary | Shared connection |
| [`common/http.rs`](./common/http.rs) | `send(app, req)` (`tower::ServiceExt::oneshot`) and `parse_json(body)` | — |
| [`common/fixtures.rs`](./common/fixtures.rs) | `TestUserSession` (auto-creates sponsor org for `SPONSOR`), `TestAdminSession` (cross-process PostgreSQL advisory lock + save/restore singleton admin) | UUID-scoped rows with explicit teardown |
| [`errors_and_validation.rs`](./errors_and_validation.rs) | Fail-closed `AppError` envelopes, `APP_ENV` production vs development middleware formatting (incl. `ValidatedJson<T>` 400 redaction), `requestId`, `ValidatedJson<T>` (`200`, `400`, `422` recursive nested fields) | Shared connection for `AppState` |
| [`auth_utils.rs`](./auth_utils.rs) | `random_token`, `sha256_bytes`, AES-256-GCM PKCE round-trip/tampering, cookie flags, `HashedNonceVerifier`, `verify_csrf_and_origin` (incl. prefix-bypass attacks) | Shared connection for `AppState` |
| [`auth_repositories.rs`](./auth_repositories.rs) | `oauth_attempts`, `users`, `identities`, `allowlist` (mixed-case + atomic bind guards + `chk_allowlist_sponsor_role` + dual-role detection), `admin_login_allowlist` (advisory-locked), `sessions` | Rolled-back SeaORM transaction per test |
| [`api_routes.rs`](./api_routes.rs) | `/`, `/api/v1`, `/health`, `/api/v1/auth/{me,csrf,logout,logout-all,google/start,google/callback}` | `TestUserSession` + explicit cleanup |
| [`rbac_and_access.rs`](./rbac_and_access.rs) | All RBAC middleware/extractors across 4 roles, `MeResponse.sponsorId`, `bootstrap_admin` (idempotency, conflicts, audited rotation + session revocation), `/api/v1/admin/sponsors`, `/api/v1/admin/access` (sponsor rules, `OC` privilege boundaries, `q`/`email` length caps, unbound email edit, bulk import truncation, immediate session revocation, revoked-actor fail-closed) | `TestAdminSession` + `TestUserSession` + explicit reverse-FK cleanup |
| [`security_adversarial.rs`](./security_adversarial.rs) | `Config` `Debug` redaction, `subtle` `ct_eq`, `tower-http` security headers/`X-Request-Id` sanitization/CORS & preflight/per-route body limits (`4 KiB`/`64 KiB`/`512 KiB`/`1 MiB`, incl. streaming `ValidatedJson`)/404 & 405 JSON envelopes, oversized & duplicate callback query params, prod vs dev CSRF error redaction, duplicate/non-UTF-8/spoofed header smuggling, cookie mismatch, cross-user allowlist mismatch, SQL injection payloads, mass assignment, `Cache-Control: no-store` | Rolled-back tx + `TestUserSession` cleanup |
| [`event_settings.rs`](./event_settings.rs) | `GET /api/v1/event` (unconfigured `404` prod vs dev redaction, `Cache-Control: no-store`, omits actor UUIDs, `UPCOMING`/`ACTIVE`/`ENDED` phases), `PATCH /api/v1/admin/event` (mandatory `showcaseReleaseAt`, `min=4`/`max=6` defaults, NUL-byte/whitespace/`rulesMarkdown` cap/multi-byte UTF-8, exact boundaries & mixed offsets, partial & cross-field invariants, audit logs, RBAC/CSRF/unknown fields/`256 KiB` Content-Length & streaming `413`), `assert_event_window_open` & `assert_showcase_open` boundary checks | Advisory-locked singleton save/restore (`727_004`) + `TestAdminSession` + `TestUserSession` |
| [`media_validation.rs`](./media_validation.rs) | Magic-byte validation (valid PNG/JPEG/WebP/MP4/WebM; rejects empty, SVG/HTML/GIF/EXE, mismatched category, unknown MP4 brand, `5 MiB + 1` / `50 MiB + 1` -> `413`), `/api/v1/media/images` auth (`401`), CSRF (`403`), and unconfigured storage fail-closed (`503`) | `TestUserSession` cleanup |
| [`live_e2e.rs`](./live_e2e.rs) | Real TCP `TcpListener` (`127.0.0.1:0`) + `reqwest::Client` E2E across `/`, `/api/v1/health`, `/api/v1/auth/{me,csrf,logout}`, `/api/v1/admin/event`, `/api/v1/event`, `/api/v1/admin/sponsors`, `/api/v1/admin/access`, and (when `S3_*` is set) real R2/MinIO PNG/MP4 uploads, byte-for-byte public fetch, and spoofed SVG-as-PNG `422` rejection | Advisory-locked singleton save/restore (`727_004`) + reverse-FK DB & object cleanup |
| [`teams.rs`](./teams.rs) | Full Teams & Membership lifecycle (`create`, `me`, `join`, `leave`, `PATCH` rename/rotate/transfer, kick, `DELETE` disband), event-window enforcement (writes `403`, reads `200` after `endAt`), `maxTeamSize` & 1-team-per-user `409`, real-DB `tokio::join!` concurrency/race tests (max-size join race, same-name & same-user double-create races with rollback check, rename conflict, leave vs disband), revoked-actor fail-closed & prod-vs-dev unknown-field error redaction, RBAC/IDOR/self-kick/NUL/body limits (`64 KiB`/`4 KiB` `413`), and full OC/Admin visibility (join codes, members[], search by name/code/email, `minMembers`/`maxMembers`/`validSize`, query caps `422`) | Advisory-locked `event_settings` window (`727_004`) + reverse-FK cleanup |
| [`users_profile.rs`](./users_profile.rs) | User profile lifecycle across all 4 roles (`ADMIN`, `OC`, `SPONSOR` with org summary, `PARTICIPANT`), `GET`/`PATCH /api/v1/users/me` (trimming, nullable URL clearing via `null` and `""`, `USER_PROFILE_UPDATED` audit log & `updatedBy`), public `GET /api/v1/users/{user_id}` (omits private `email`), concurrent `PATCH` serialization (`FOR UPDATE`, no lost updates), validation/CSRF/body-limit (`64 KiB` `413`)/invalid UUID/404, revoked & disabled user fail-closed (`401` self / `404` public), and prod-vs-dev unknown-field error redaction | `TestAdminSession` + `TestUserSession` + reverse-FK cleanup |

## Running Tests

Ensure `DATABASE_URL` points to a running PostgreSQL instance (loaded from `.env` or environment):

```bash
cargo test --workspace --all-targets --all-features
```
