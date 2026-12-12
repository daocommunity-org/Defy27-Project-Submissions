# Agent Guidelines — `project_submission`

## Crate & Stack

- **Crate Name**: `project_submission` (defined in `Cargo.toml`)
- **Language / Edition**: Rust (Edition 2024)
- **Web Framework**: Axum (`axum = "0.8.9"`) on Tokio (`tokio = "1.54.1"`)
- **Database / ORM**: SeaORM (`sea-orm = "2.0.4"`, PostgreSQL via `sqlx-postgres`)
- **Validation & Serialization**: `serde`, `serde_json`, `validator`

## Architecture & Conventions

### 1. Strict Separation of Handlers and Routes
- **One file per handler, one file per route**:
  - Each endpoint handler MUST live in its own dedicated file under `src/handlers/v<N>/<resource>.rs`.
  - Each route definition MUST live in its own dedicated file under `src/routes/v<N>/<resource>.rs`, exposing `pub fn router() -> Router`.
- **No handler logic in routes, no route registration in handlers**:
  - Handlers only extract HTTP inputs, invoke service/domain logic, and return HTTP responses.
  - Routes only map HTTP methods/paths to handler functions.

### 2. Versioned Router Composition
- **Per-version aggregation**: `src/routes/v1/mod.rs` exports all v1 route modules and merges/nests them into `pub fn router() -> Router`.
- **Top-level composition**: `src/routes/mod.rs` exports `pub fn create_router() -> Router`, which merges top-level endpoints (e.g. `/` and `/health`) and nests versioned routers (e.g. `.nest("/api/v1", v1::router())`, and future `.nest("/api/v2", v2::router())`, `/api/v3`, etc.).
- **Clean entrypoint**: `src/main.rs` should stay minimal — import `project_submission::routes::create_router`, bind `TcpListener`, and call `axum::serve(listener, app)`. Do not add extra middleware/tracing/logging setup to `main.rs` unless explicitly requested.

### 3. Documentation Standards
- **Rustdoc**: Every module (`//!`) and every public item/function (`///`) under `src/` MUST have clear doc comments.
- **Folder `README.md` files**: Maintain detailed `README.md` files in **every** subfolder under `src/` (e.g., `src/config/README.md`, `src/utils/README.md`, `src/utils/db/README.md`, `src/handlers/README.md`, `src/handlers/v1/README.md`, `src/routes/README.md`, `src/routes/v1/README.md`) and update them whenever you add or modify code in that subfolder, documenting:
  - Exact file paths and public function/struct signatures
  - What each module/route/handler expects (env vars, parameters, headers, body, state)
  - What it returns (types, status codes, `Content-Type`, exact response body)
  - Which functions/handlers it calls and any reachable URLs

### 4. Current Endpoints (v1)
- `GET /` and `GET /api/v1/` -> `crate::handlers::v1::root::root_handler` -> `200 OK` (`text/plain`), `"Root Handler"`
- `GET /health` and `GET /api/v1/health` -> `crate::handlers::v1::health::health_handler` -> `200 OK` (`application/json`), `{"status":"ok","database":"connected"}` (or `503 Service Unavailable` if DB ping fails)

## Verification

Before finishing any code or documentation change, run:
```bash
cargo fmt --check && cargo check && cargo doc --no-deps
```
Ensure zero errors and zero compiler/doc warnings.
