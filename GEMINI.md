# Gemini Instructions — `project_submission`

## Stack

- **Crate**: `project_submission` (Rust Edition 2024)
- **Web / Async / Middleware**: Axum `0.8.9`, Tokio `1.54.1`, Tower `0.5.3`, `tower-http = "0.6.11"`
- **Database / ORM**: SeaORM `2.0.4` (PostgreSQL via `sqlx-postgres`)
- **Auth / Crypto**: `openidconnect = "4.1.0"`, `subtle = "2.6"`, `aes-gcm`, `sha2`, `rand`
- **Validation / JSON**: `serde`, `serde_json`, `validator`

---

## Engineering Workflow (Follow in Order on Every Task)

### 1. Branch
- Never commit directly to `main`; always work on a dedicated feature or fix branch.

### 2. Implement (Libraries First & Strict Modular Architecture)
- **Use established crates & predefined idioms first**: Maximize `tokio`, `tower`, `tower-http`, `axum`, `subtle`, and `openidconnect` primitives (`ServiceBuilder`, `CorsLayer`, `RequestBodyLimitLayer`, `TimeoutLayer`, `SetRequestIdLayer`/`PropagateRequestIdLayer`, `SetResponseHeaderLayer`, `axum::middleware::from_fn_with_state`, `FromRequest`/`FromRequestParts`, `subtle::ConstantTimeEq`) instead of hand-rolling infrastructure or crypto plumbing.
- **Layer flow**: `routes -> handlers -> services -> repositories -> models` (with `config`, `dto`, `errors`, `middleware`, `utils`).
- **One item / one function per file** (even 10 lines) inside `<module>/mod.rs` folders.
  - Keep `mod.rs` lean: **only** `pub mod` and `pub use` re-exports — zero logic, structs, enums, or DB queries.
- **Thin handlers**: Extract HTTP inputs (`State`, `AuthContext`, `ValidatedJson<T>`, `Query`, `Path`, `CookieJar`), call `services::*`, return `AppResult<impl IntoResponse>`. Enforce cross-cutting auth/CSRF/error rules in Tower/Axum middleware.
- **Environment-aware error handling (fail-closed) & validation**:
  - Use `AppResult<T>` / `AppError` (`src/errors/`) emitting `{"error":{"code":"...","message":"...","fields":[...],"requestId":"..."}}`.
  - Default `APP_ENV=production`: return generic, non-leaky messages (no SQL, parse internals, stack traces, or exact auth/CSRF failure hints). `APP_ENV=development` substitutes clear diagnostic messages via `format_error_response` middleware.
  - Use `ValidatedJson<T>` (`src/middleware/validate.rs`) on write endpoints (`400 BAD_REQUEST` on parse/unknown fields, `422 VALIDATION_FAILED` with recursive `fields[]`).
- **Minimal entrypoint**: Keep `src/main.rs` minimal (`Config::from_env()`, `connect_db`, `Migrator::up`, `AppState`, `create_router`, `TcpListener`, `axum::serve`).

### 3. Threat-Model & Harden (Security First)
- Security is the primary concern on every change.
- After every edit, ask: *"What are all the ways a malicious user could exploit or manipulate this?"*
- Check and harden against:
  - Auth/session bypass, cookie name/flag mismatches, revoked/disabled/expired sessions, cross-user binding mismatches, dual-role ambiguity
  - CSRF, `Origin`/`Referer` prefix or subdomain spoofing, duplicate header smuggling, non-UTF-8 headers
  - Timing side-channels on token/hash/nonce comparisons (always use `subtle`-backed `ct_eq`)
  - Replay attacks and TOCTOU races (atomic updates / `FOR UPDATE` locking inside transactions)
  - IDOR / cross-tenant access, privilege escalation, mass assignment / unknown fields (`#[serde(deny_unknown_fields)]` + `validator::Validate`)
  - SQL, header, or cookie injection, open redirects, permanent JWKS caching, and secret/SQL/error leakage (`Debug` redaction + fail-closed production errors)

### 4. Write Clean, Modular & Adversarial Tests
- Keep tests cleanly organized under `tests/`:
  - Shared helpers: `tests/common/` (lean `mod.rs` + `config.rs`, `db.rs`, `http.rs`, `fixtures.rs`)
  - Focused suites: `errors_and_validation.rs`, `auth_utils.rs`, `auth_repositories.rs`, `api_routes.rs`, `security_adversarial.rs`
- Always write dedicated adversarial security/abuse tests alongside happy-path tests (including production vs development error redaction and middleware headers/limits/CORS).
- **Strict DB isolation**: Rolled-back SeaORM transactions for repository tests; UUID-scoped fixtures with reverse-FK `cleanup` for HTTP tests.
- **Test Integrity Rule**: Never weaken assertions or bend production code just to satisfy a failing test. Fix production code only when logic is genuinely buggy; fix a test only when its expectation or setup is logically wrong.

### 5. Document & Verify Locally
- Add `//!` module docs and `///` item docs to all public items under `src/`.
- Update `README.md` in every touched `src/**` subfolder and `tests/README.md`.
- Run the full verification suite locally (see [Verification](#verification)) with zero errors and zero warnings.

### 6. Open / Update PR & Spawn Subagent Review
- Push the feature branch and open or update a PR with a clean, structured, accurate description.
- **Always spawn a subagent** after raising or updating a PR to independently review the PR diff for security vulnerabilities, edge cases, architecture violations, and test quality. Fix any valid findings and push.

### 7. Wait for CI/CD Green
- Always wait for every CI/CD check (`rustfmt`, `clippy`, `check`, `test`, `rustdoc`, `markdownlint`, relative link check, `cargo-audit`) to finish before concluding.
- If any check fails, diagnose, fix, push, and re-verify until all checks pass.

---

## Current Endpoints (v1)

| Method | Path | Handler | Response |
| :--- | :--- | :--- | :--- |
| `GET` | `/` and `/api/v1` | `root_handler` | `200 OK` (`text/plain`), `"Root Handler"` |
| `GET` | `/health` and `/api/v1/health` | `health_handler` | `200 OK` (`{"status":"ok","database":"connected"}`) or `503` |
| `GET` | `/api/v1/auth/google/start` | `google_start_handler` | `302 Found` to Google OIDC + `oauth_bind` cookie (or `503`) |
| `GET` | `/api/v1/auth/google/callback` | `google_callback_handler` | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie (or `/login?error=ACCESS_DENIED\|LOGIN_FAILED`) |
| `GET` | `/api/v1/auth/me` | `me_handler` | `200 OK` `MeResponse` (`user`, `role`) (or `401`) |
| `GET` | `/api/v1/auth/csrf` | `csrf_handler` | `200 OK` `CsrfResponse` (`csrfToken`) (or `401`) |
| `POST` | `/api/v1/auth/logout` | `logout_handler` | `204 No Content`, `Cache-Control: no-store` (`require_csrf_middleware`; revokes current session, clears cookie) |
| `POST` | `/api/v1/auth/logout-all` | `logout_all_handler` | `204 No Content`, `Cache-Control: no-store` (`require_csrf_middleware`; revokes all user sessions, clears cookie) |

---

## Verification

```bash
cargo fmt --all -- --check && \
cargo clippy --workspace --all-targets --all-features -- -D warnings && \
cargo check --workspace --all-targets --all-features && \
cargo test --workspace --all-targets --all-features && \
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
