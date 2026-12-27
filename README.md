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
| [`src/errors/`](./src/errors/README.md) | Centralized `AppError`, `AppResult<T>`, `FieldError`, and shared `ErrorEnvelope`/`ErrorBody` |
| [`src/handlers/`](./src/handlers/README.md) | Thin versioned Axum HTTP handlers (`v1/`) |
| [`src/middleware/`](./src/middleware/README.md) | `http/`, `extractors/`, `auth/`, and `rbac/` middleware & extractors |
| [`src/migrations/`](./src/migrations/README.md) | SeaORM SQL migrations run automatically on startup |
| [`src/models/`](./src/models/README.md) | SeaORM entity models and PostgreSQL enum mappings |
| [`src/repositories/`](./src/repositories/README.md) | Database queries and mutations (`audit/`, `auth/`, `event/`, `sponsors/`) |
| [`src/routes/`](./src/routes/README.md) | Versioned Axum router composition (`v1/`) |
| [`src/services/`](./src/services/README.md) | Shared (`common/`) and versioned (`v1/`) business logic services |
| [`src/state/`](./src/state/README.md) | Shared `AppState` (DB pool, `Config`, optional `StorageClient`, TTL-cached OIDC client) |
| [`src/utils/`](./src/utils/README.md) | Shared `auth/`, `db/`, `serde/`, `storage/`, and `validation/` helpers |
| [`tests/`](./tests/README.md) | Integration test suites (errors/validation, auth utils, repositories, HTTP routes) |

Platform design specifications live in [`spec/README.md`](./spec/README.md).
The full implemented API reference (auth, pagination, body/field limits, endpoints) lives in [`docs/API.md`](./docs/API.md).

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
| `S3_ENDPOINT` | For uploads | `""` | S3-compatible endpoint (MinIO locally, Cloudflare R2 in production) |
| `S3_REGION` | No | `auto` | S3 signing region (`auto` for Cloudflare R2) |
| `S3_BUCKET` | For uploads | `""` | Target bucket name for uploaded images and videos |
| `S3_ACCESS_KEY_ID` | For uploads | `""` | S3/R2 access key ID |
| `S3_SECRET_ACCESS_KEY` | For uploads | `""` | S3/R2 secret access key |
| `S3_PUBLIC_BASE_URL` | No | `""` | Optional public CDN/custom-domain base URL |
| `S3_FORCE_PATH_STYLE` | No | `false` | Forces path-style addressing (`true` for MinIO, `false` for R2) |

Copy [`.env.example`](./.env.example) to `.env` for local defaults (Docker Compose Postgres + MinIO).

### Local Docker Stack (Postgres + R2-Compatible MinIO)

```bash
docker compose up -d
```

Starts PostgreSQL (`127.0.0.1:5433`, compatible with **Neon Postgres** in production) and S3/R2-compatible object storage (`127.0.0.1:9000`, bucket `hackathon-media`, console at `http://127.0.0.1:9001`).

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

3. Seed the singleton root `ADMIN` allowlist offline before testing OAuth login:

   ```bash
   cargo run --bin bootstrap_admin -- --email your-email@gmail.com
   ```

   To rotate the root admin offline (revokes all active admin sessions and writes an `audit_logs` entry):

   ```bash
   cargo run --bin bootstrap_admin -- --email new-admin@gmail.com --rotate --reason "Handover"
   ```

4. Open `http://localhost:3000/api/v1/auth/google/start` in a browser to complete sign-in, then inspect `http://localhost:3000/api/v1/auth/me`.

## Current Endpoints (v1)

| Method | Path | Handler | Response |
| :--- | :--- | :--- | :--- |
| `GET` | `/` and `/api/v1` | `root_handler` | `200 OK` (`text/plain`), `"Root Handler"` |
| `GET` | `/health` and `/api/v1/health` | `health_handler` | `200 OK` (`{"status":"ok","database":"connected"}`) or `503` |
| `GET` | `/api/v1/auth/google/start` | `google_start_handler` | `302 Found` to Google OIDC + `oauth_bind` cookie |
| `GET` | `/api/v1/auth/google/callback` | `google_callback_handler` | `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie |
| `GET` | `/api/v1/auth/me` | `me_handler` | `200 OK` JSON (`user`, `role`, optional `sponsorId`) |
| `GET` | `/api/v1/auth/csrf` | `csrf_handler` | `200 OK` JSON (`csrfToken`) |
| `POST` | `/api/v1/auth/logout` | `logout_handler` | `204 No Content` (revokes current session) |
| `POST` | `/api/v1/auth/logout-all` | `logout_all_handler` | `204 No Content` (revokes all user sessions) |
| `GET` | `/api/v1/users/me` | `get_my_profile_handler` | `200 OK` own profile, `role`, and `sponsor` org when `SPONSOR` (`no-store`) |
| `PATCH` | `/api/v1/users/me` | `update_my_profile_handler` | `200 OK` updated profile (all roles + CSRF + `64 KiB` limit + audit log) |
| `GET` | `/api/v1/users/{user_id}` | `get_public_profile_handler` | `200 OK` public profile (`role`, optional `sponsor`; omits `email`) or `404` |
| `GET` | `/api/v1/event` | `get_event_handler` | `200 OK` public event settings & phase state (`no-store`) or `404` |
| `PATCH` | `/api/v1/admin/event` | `update_event_handler` | `200 OK` event settings (root `ADMIN` only + CSRF + `256 KiB` limit) |
| `POST` | `/api/v1/media/images` | `upload_image_handler` | `201 Created` uploaded PNG/JPEG/WebP metadata (auth + CSRF, max `5 MiB`) |
| `POST` | `/api/v1/media/videos` | `upload_video_handler` | `201 Created` uploaded MP4/WebM metadata (auth + CSRF, max `50 MiB`) |
| `POST` | `/api/v1/teams` | `create_team_handler` | `201 Created` team + join code (`PARTICIPANT` + CSRF + event window) |
| `GET` | `/api/v1/teams/me` | `get_my_team_handler` | `200 OK` caller's team (`joinCode` leader-only) or `404` |
| `POST` | `/api/v1/teams/join` | `join_team_handler` | `200 OK` joined team (`PARTICIPANT` + CSRF + event window) |
| `POST` | `/api/v1/teams/leave` | `leave_team_handler` | `204 No Content` (disbands if solo leader) |
| `PATCH` | `/api/v1/teams/{team_id}` | `update_team_handler` | `200 OK` rename / rotate code / transfer leadership (leader + CSRF) |
| `DELETE` | `/api/v1/teams/{team_id}/members/{user_id}` | `remove_team_member_handler` | `204 No Content` remove member (leader + CSRF) |
| `DELETE` | `/api/v1/teams/{team_id}` | `disband_team_handler` | `204 No Content` disband team (leader + CSRF) |
| `GET` | `/api/v1/admin/teams` | `list_admin_teams_handler` | `200 OK` paginated full teams, join codes & members (`OC`/`ADMIN`) |
| `GET` | `/api/v1/admin/teams/{team_id}` | `get_admin_team_handler` | `200 OK` single full team (`OC`/`ADMIN`) or `404` |
| `GET` | `/api/v1/tracks` | `list_tracks_handler` | `200 OK` paginated public tracks & prizes (`MAIN`/`SPONSOR`) |
| `GET` | `/api/v1/tracks/{track_id}` | `get_track_handler` | `200 OK` single track with nested prizes or `404` |
| `POST` | `/api/v1/admin/tracks` | `create_track_handler` | `201 Created` track (root `ADMIN` only + CSRF) |
| `PATCH` | `/api/v1/admin/tracks/{track_id}` | `update_track_handler` | `200 OK` updated track (root `ADMIN` only + CSRF) |
| `DELETE` | `/api/v1/admin/tracks/{track_id}` | `delete_track_handler` | `204 No Content` deletes track & cascades prizes (root `ADMIN` only + CSRF) |
| `POST` | `/api/v1/admin/tracks/{track_id}/prizes` | `create_track_prize_handler` | `201 Created` track prize (root `ADMIN` only + CSRF) |
| `PATCH` | `/api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `update_track_prize_handler` | `200 OK` updated track prize (root `ADMIN` only + CSRF) |
| `DELETE` | `/api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `delete_track_prize_handler` | `204 No Content` deletes track prize (root `ADMIN` only + CSRF) |
| `GET` | `/api/v1/admin/sponsors` | `list_sponsors_handler` | `200 OK` paginated sponsor orgs (`OC`/`ADMIN`) |
| `GET` | `/api/v1/admin/sponsors/{sponsor_id}` | `get_sponsor_handler` | `200 OK` sponsor org or `404` (`OC`/`ADMIN`) |
| `POST` | `/api/v1/admin/sponsors` | `create_sponsor_handler` | `201 Created` sponsor org (root `ADMIN` only + CSRF) |
| `PATCH` | `/api/v1/admin/sponsors/{sponsor_id}` | `update_sponsor_handler` | `200 OK` sponsor org (root `ADMIN` only + CSRF) |
| `GET` | `/api/v1/admin/access` | `list_access_handler` | `200 OK` role-scoped allowlist (`OC`/`ADMIN`) |
| `POST` | `/api/v1/admin/access` | `create_access_handler` | `201 Created` allowlist entry (`OC`/`ADMIN` + CSRF) |
| `POST` | `/api/v1/admin/access/import` | `import_access_handler` | `200 OK` bulk `PARTICIPANT` import (`OC`/`ADMIN` + CSRF) |
| `PATCH` | `/api/v1/admin/access/{access_id}/email` | `update_access_email_handler` | `200 OK` unbound email edit (`OC`/`ADMIN` + CSRF) |
| `PATCH` | `/api/v1/admin/access/{access_id}` | `update_access_role_handler` | `200 OK` role change (root `ADMIN` only + CSRF, revokes sessions) |
| `POST` | `/api/v1/admin/access/{access_id}/revoke` | `revoke_access_handler` | `200 OK` soft-revoke (`OC`/`ADMIN` + CSRF, revokes sessions) |
| `POST` | `/api/v1/admin/access/{access_id}/restore` | `restore_access_handler` | `200 OK` restore (`OC`/`ADMIN` + CSRF, old sessions stay dead) |

## Verification

Run the same checks enforced by CI:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
