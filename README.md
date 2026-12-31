# `Defy27-Project-Submissions`

Monorepo for the Defy '27 hackathon project submissions platform:

- [`backend/`](./backend/) — Rust (Edition 2024), Axum, SeaORM, PostgreSQL, Google OpenID Connect, Cloudflare R2/S3
- `frontend/` — Next.js (App Router), TypeScript, Tailwind CSS, shadcn/ui *(coming next)*
- **Full API Reference**: [`docs/API.md`](./docs/API.md) (schemas, pagination, body/field limits, error envelopes, rate limiting)
- **Design Specs**: [`spec/README.md`](./spec/README.md)

## Architecture (`backend/`)

Requests follow a strict layered flow with one item / one function per file and lean `mod.rs` re-exports:

```text
routes -> handlers -> services -> repositories -> models
```

- [`backend/src/config/`](./backend/src/config/README.md) — Typed environment configuration (`Config::from_env()`)
- [`backend/src/dto/`](./backend/src/dto/README.md) — Versioned request and response DTOs (`v1/`)
- [`backend/src/errors/`](./backend/src/errors/README.md) — Centralized `AppError`, `AppResult<T>`, and `ErrorEnvelope`
- [`backend/src/handlers/`](./backend/src/handlers/README.md) — Thin versioned Axum HTTP handlers (`v1/`)
- [`backend/src/middleware/`](./backend/src/middleware/README.md) — HTTP, load-shedding, rate-limiting, extractor, auth/CSRF, and RBAC middleware
- [`backend/src/migrations/`](./backend/src/migrations/README.md) — SeaORM SQL migrations run automatically on startup
- [`backend/src/models/`](./backend/src/models/README.md) — SeaORM entity models and PostgreSQL enum mappings
- [`backend/src/repositories/`](./backend/src/repositories/README.md) — Database layer (`audit/`, `auth/`, `event/`, `projects/`, `sponsors/`, `teams/`, `tracks/`)
- [`backend/src/routes/`](./backend/src/routes/README.md) — Versioned Axum router composition (`v1/`)
- [`backend/src/services/`](./backend/src/services/README.md) — Shared (`common/`) and versioned (`v1/`) business logic
- [`backend/src/state/`](./backend/src/state/README.md) — Shared `AppState` (DB pool, config, optional R2/S3 client, `RateLimiter`, in-flight semaphore, TTL-cached OIDC)
- [`backend/src/utils/`](./backend/src/utils/README.md) — Shared `auth/`, `csv/`, `db/`, `projects/`, `rate_limit/`, `serde/`, `storage/`, `teams/`, and `validation/` helpers
- [`backend/tests/`](./backend/tests/README.md) — Integration, concurrency, E2E, and adversarial security tests

## Environment Variables

Copy [`backend/.env.example`](./backend/.env.example) to `backend/.env` for local defaults (Docker Compose Postgres + MinIO).

### Core

- `DATABASE_URL` *(required)* — PostgreSQL connection URL
- `APP_ENV` *(default: `production`)* — `production` redacts error details; `development` returns diagnostic messages
- `HOST` *(default: `0.0.0.0`)* / `PORT` *(default: `3000`)* — Server bind address
- `FRONTEND_ORIGIN` *(default: `http://localhost:5173`)* — Trusted origin for redirects, CORS, and CSRF checks
- `COOKIE_SECURE` *(default: `true`)* — Enables `Secure` and `__Host-` cookie prefixes (`false` for local HTTP)
- `RATE_LIMIT_ENABLED` *(default: `true`)* — Enables venue-safe in-memory per-user / global rate limiting
- `MAX_IN_FLIGHT_REQUESTS` *(default: `256`)* — Global in-flight cap (`1..=65536`) before `503` load shedding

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
- `MEDIA_IMAGES_WEBP_ONLY` *(default: `false`)* — Restrict image uploads to verified WebP

## Local Setup

1. Start PostgreSQL (`127.0.0.1:5433`) and R2-compatible MinIO (`127.0.0.1:9000`, console `:9001`):

   ```bash
   docker compose up -d
   ```

2. Configure `backend/.env` from [`backend/.env.example`](./backend/.env.example), then run the backend server (migrations apply automatically on startup):

   ```bash
   cd backend
   cargo run
   ```

3. Seed the singleton root `ADMIN` allowlist offline before signing in:

   ```bash
   cd backend
   cargo run --bin bootstrap_admin -- --email your-email@gmail.com
   ```

   To rotate the root admin (revokes all active admin sessions and writes an `audit_logs` entry):

   ```bash
   cd backend
   cargo run --bin bootstrap_admin -- --email new-admin@gmail.com --rotate --reason "Handover"
   ```

4. Visit `http://localhost:3000/api/v1/auth/google/start` to test OAuth login, then check `http://localhost:3000/api/v1/auth/me`.

## API Overview (v1)

See [`docs/API.md`](./docs/API.md) for request/response schemas, validation caps, pagination, rate limiting, and CSRF rules.

## Verification

Run the same backend checks enforced by CI:

```bash
cd backend
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
