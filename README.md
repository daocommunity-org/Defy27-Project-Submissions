# `project_submission`

Backend API for the Defy '27 hackathon project submissions platform, built with Rust (Edition 2024), Axum, SeaORM, PostgreSQL, and Google OpenID Connect.

- **Full API Reference**: [`docs/API.md`](./docs/API.md) (schemas, pagination, body/field limits, error envelopes)
- **Design Specs**: [`spec/README.md`](./spec/README.md)

## Architecture

Requests follow a strict layered flow with one item / one function per file and lean `mod.rs` re-exports:

```text
routes -> handlers -> services -> repositories -> models
```

- [`src/config/`](./src/config/README.md) — Typed environment configuration (`Config::from_env()`)
- [`src/dto/`](./src/dto/README.md) — Versioned request and response DTOs (`v1/`)
- [`src/errors/`](./src/errors/README.md) — Centralized `AppError`, `AppResult<T>`, and `ErrorEnvelope`
- [`src/handlers/`](./src/handlers/README.md) — Thin versioned Axum HTTP handlers (`v1/`)
- [`src/middleware/`](./src/middleware/README.md) — HTTP, extractor, auth/CSRF, and RBAC middleware
- [`src/migrations/`](./src/migrations/README.md) — SeaORM SQL migrations run automatically on startup
- [`src/models/`](./src/models/README.md) — SeaORM entity models and PostgreSQL enum mappings
- [`src/repositories/`](./src/repositories/README.md) — Database layer (`audit/`, `auth/`, `event/`, `sponsors/`, `teams/`, `tracks/`)
- [`src/routes/`](./src/routes/README.md) — Versioned Axum router composition (`v1/`)
- [`src/services/`](./src/services/README.md) — Shared (`common/`) and versioned (`v1/`) business logic
- [`src/state/`](./src/state/README.md) — Shared `AppState` (DB pool, config, optional R2/S3 client, TTL-cached OIDC)
- [`src/utils/`](./src/utils/README.md) — Shared `auth/`, `db/`, `serde/`, `storage/`, `teams/`, and `validation/` helpers
- [`tests/`](./tests/README.md) — Integration, concurrency, E2E, and adversarial security tests

## Environment Variables

Copy [`.env.example`](./.env.example) to `.env` for local defaults (Docker Compose Postgres + MinIO).

### Core

- `DATABASE_URL` *(required)* — PostgreSQL connection URL
- `APP_ENV` *(default: `production`)* — `production` redacts error details; `development` returns diagnostic messages
- `HOST` *(default: `0.0.0.0`)* / `PORT` *(default: `3000`)* — Server bind address
- `FRONTEND_ORIGIN` *(default: `http://localhost:5173`)* — Trusted origin for redirects, CORS, and CSRF checks
- `COOKIE_SECURE` *(default: `true`)* — Enables `Secure` and `__Host-` cookie prefixes (`false` for local HTTP)

### Google OAuth

- `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` *(required for OAuth)* — Google OAuth 2.0 credentials
- `GOOGLE_REDIRECT_URI` *(default: `http://localhost:3000/api/v1/auth/google/callback`)* — OAuth callback URL
- `OAUTH_PKCE_KEY` *(required when `COOKIE_SECURE=true`)* — Secret hashed (SHA-256) into an AES-256-GCM key for PKCE encryption

### Object Storage (Cloudflare R2 / MinIO)

- `S3_ENDPOINT` / `S3_BUCKET` *(required for uploads)* — S3-compatible endpoint and bucket name
- `S3_ACCESS_KEY_ID` / `S3_SECRET_ACCESS_KEY` *(required for uploads)* — Storage credentials
- `S3_REGION` *(default: `auto`)* — Signing region (`auto` for Cloudflare R2)
- `S3_PUBLIC_BASE_URL` *(optional)* — Public CDN or custom-domain base URL
- `S3_FORCE_PATH_STYLE` *(default: `false`)* — Set `true` for MinIO, `false` for R2

## Local Setup

1. Start PostgreSQL (`127.0.0.1:5433`) and R2-compatible MinIO (`127.0.0.1:9000`, console `:9001`):

   ```bash
   docker compose up -d
   ```

2. Configure `.env` from [`.env.example`](./.env.example), then run the server (migrations apply automatically on startup):

   ```bash
   cargo run
   ```

3. Seed the singleton root `ADMIN` allowlist offline before signing in:

   ```bash
   cargo run --bin bootstrap_admin -- --email your-email@gmail.com
   ```

   To rotate the root admin (revokes all active admin sessions and writes an `audit_logs` entry):

   ```bash
   cargo run --bin bootstrap_admin -- --email new-admin@gmail.com --rotate --reason "Handover"
   ```

4. Visit `http://localhost:3000/api/v1/auth/google/start` to test OAuth login, then check `http://localhost:3000/api/v1/auth/me`.

## API Overview (v1)

See [`docs/API.md`](./docs/API.md) for request/response schemas, validation caps, pagination, and CSRF rules.

- **System**: `GET /`, `GET /health` (also under `/api/v1`)
- **Auth & Sessions** (`/api/v1/auth`): `GET /google/start`, `GET /google/callback`, `GET /me`, `GET /csrf`, `POST /logout`, `POST /logout-all`
- **User Profiles** (`/api/v1/users`): `GET /me`, `PATCH /me` (all roles), `GET /{user_id}` (public, omits `email`)
- **Event Settings**: `GET /api/v1/event` (public), `PATCH /api/v1/admin/event` (root `ADMIN`)
- **Media Uploads** (`/api/v1/media`): `POST /images` (`5 MiB`), `POST /videos` (`50 MiB`) — magic-byte verified
- **Teams** (`/api/v1/teams`, `PARTICIPANT`): `POST /`, `GET /me`, `POST /join`, `POST /leave`, `PATCH /{team_id}`, `DELETE /{team_id}/members/{user_id}`, `DELETE /{team_id}`
- **Projects** (`/api/v1/projects`, `PARTICIPANT`): `POST /`, `GET /me`, `PATCH /me`, `POST /me/submit` (multi-step drafts, optimistic `expectedRevision`, 6-bucket tech stack, deployments, YouTube/Drive checks, sponsor applications)
- **Tracks & Prizes**:
  - Public: `GET /api/v1/tracks`, `GET /api/v1/tracks/{track_id}`
  - Root `ADMIN`: `POST / PATCH / DELETE /api/v1/admin/tracks[/{track_id}]` and `.../prizes[/{prize_id}]`
- **Admin — Teams** (`/api/v1/admin/teams`, `OC` / `ADMIN`): `GET /`, `GET /{team_id}`
- **Admin — Sponsors** (`/api/v1/admin/sponsors`): `GET /`, `GET /{sponsor_id}` (`OC` / `ADMIN`); `POST /`, `PATCH /{sponsor_id}` (root `ADMIN`)
- **Admin — Access** (`/api/v1/admin/access`, `OC` / `ADMIN`): `GET /`, `POST /`, `POST /import`, `PATCH /{access_id}/email`, `POST /{access_id}/revoke`, `POST /{access_id}/restore`; `PATCH /{access_id}` (root `ADMIN`)

## Verification

Run the same checks enforced by CI:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
