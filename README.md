# `project_submission`

Backend API for the hackathon project submissions platform, built with Rust (Edition 2024), Axum, SeaORM, PostgreSQL, and Google OpenID Connect (`openidconnect`).

## Architecture

Requests follow a strict layered flow with one item / one function per file and lean `mod.rs` re-exports:

```text
routes -> handlers -> services -> repositories -> models
```

| Folder | Responsibility |
| :--- | :--- |
| [`src/config/`](./src/config/README.md) | Typed environment configuration (`Config::from_env()`) |
| [`src/dto/`](./src/dto/README.md) | Versioned request and response DTOs |
| [`src/errors/`](./src/errors/README.md) | Centralized `AppError`, `AppResult<T>`, `FieldError`, and uniform JSON error envelope |
| [`src/handlers/`](./src/handlers/README.md) | Thin versioned Axum HTTP handlers |
| [`src/middleware/`](./src/middleware/README.md) | `AuthContext` session extractor, CSRF/Origin verification, and `ValidatedJson<T>` |
| [`src/migrations/`](./src/migrations/README.md) | SeaORM SQL migrations run automatically on startup |
| [`src/models/`](./src/models/README.md) | SeaORM entity models and PostgreSQL enum mappings |
| [`src/repositories/`](./src/repositories/README.md) | Database queries and mutations (generic over `ConnectionTrait`) |
| [`src/routes/`](./src/routes/README.md) | Versioned Axum router composition (`create_router(state)`) |
| [`src/services/`](./src/services/README.md) | Business logic, allowlist gating, and transaction orchestration |
| [`src/utils/`](./src/utils/README.md) | Shared DB pool and Google OIDC / cookie / crypto helpers |
| [`tests/`](./tests/README.md) | Integration test suites (errors/validation, auth utils, repositories, HTTP routes) |

Platform design specifications live in [`spec/README.md`](./spec/README.md).

## Environment Variables

| Variable | Required | Default | Description |
| :--- | :--- | :--- | :--- |
| `APP_ENV` | No | `production` | Runtime mode (`production` redacts error details; `development` emits clear diagnostic messages) |
| `DATABASE_URL` | Yes | — | PostgreSQL connection URL for SeaORM |
| `HOST` | No | `0.0.0.0` | HTTP server bind host |
| `PORT` | No | `3000` | HTTP server bind port |
| `GOOGLE_CLIENT_ID` | For OAuth | `""` | Google OAuth 2.0 Client ID |
| `GOOGLE_CLIENT_SECRET` | For OAuth | `""` | Google OAuth 2.0 Client Secret |
| `GOOGLE_REDIRECT_URI` | No | `http://localhost:3000/api/v1/auth/google/callback` | Registered Google OAuth callback URL |
| `FRONTEND_ORIGIN` | No | `http://localhost:5173` | Trusted frontend origin for redirects and CSRF `Origin` checks |
| `OAUTH_PKCE_KEY` | When `COOKIE_SECURE=true` | dev fallback | Secret hashed (SHA-256) into an AES-256-GCM key for encrypting PKCE verifiers |
| `COOKIE_SECURE` | No | `true` | Enables `Secure` and `__Host-` cookie prefixes (`false` for local HTTP) |

## Local Setup

1. Create a `.env` file in the repository root (ignored by `.gitignore`):

   ```env
   DATABASE_URL="postgres://local_db:local_db@localhost:5432/project_submission"
   APP_ENV=development
   HOST=0.0.0.0
   PORT=3000
   GOOGLE_CLIENT_ID="your-google-client-id"
   GOOGLE_CLIENT_SECRET="your-google-client-secret"
   GOOGLE_REDIRECT_URI="http://localhost:3000/api/v1/auth/google/callback"
   FRONTEND_ORIGIN="http://localhost:5173"
   OAUTH_PKCE_KEY="dev-local-pkce-secret-change-in-prod"
   COOKIE_SECURE=false
   ```

2. Ensure PostgreSQL is running and the target database exists, then start the server (pending migrations run automatically via `Migrator::up`):

   ```bash
   cargo run
   ```

3. Seed your Google email into the singleton admin allowlist before testing OAuth login:

   ```sql
   INSERT INTO admin_login_allowlist (email) VALUES ('your-email@gmail.com');
   ```

4. Open `http://localhost:3000/api/v1/auth/google/start` in a browser to complete sign-in, then inspect `http://localhost:3000/api/v1/auth/me`.

## Current Endpoints (v1)

| Method | Path | Handler | Response |
| :--- | :--- | :--- | :--- |
| `GET` | `/` and `/api/v1` | `root_handler` | `200 OK` (`text/plain`), `"Root Handler"` |
| `GET` | `/health` and `/api/v1/health` | `health_handler` | `200 OK` (`{"status":"ok","database":"connected"}`) or `503` |
| `GET` | `/api/v1/auth/google/start` | `google_start_handler` | `302 Found` to Google OIDC + `oauth_bind` cookie |
| `GET` | `/api/v1/auth/google/callback` | `google_callback_handler` | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie |
| `GET` | `/api/v1/auth/me` | `me_handler` | `200 OK` JSON (`user`, `role`) |
| `GET` | `/api/v1/auth/csrf` | `csrf_handler` | `200 OK` JSON (`csrfToken`) |
| `POST` | `/api/v1/auth/logout` | `logout_handler` | `204 No Content` (revokes current session) |
| `POST` | `/api/v1/auth/logout-all` | `logout_all_handler` | `204 No Content` (revokes all user sessions) |

## Verification

Run the same checks enforced by CI:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
