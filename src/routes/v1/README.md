# API v1 Routes (`src/routes/v1/`)

Route definitions for API version `v1`. Each resource/endpoint has its own file exposing `pub fn router() -> Router`, and `src/routes/v1/mod.rs` merges them together.

---

## Aggregator (`src/routes/v1/mod.rs`)

- **Function**: `pub fn router(state: &AppState) -> Router<AppState>`
- **Takes**: `state: &AppState` (passed to `auth::router(state)` for route-level middleware).
- **Returns**: `axum::Router<AppState>` containing all v1 routes.
- **Calls**:
  - `root::router()` (merged)
  - `health::router()` (merged)
  - `auth::router(state)` (nested at `/auth` — see [`auth/README.md`](./auth/README.md))
  - `event::router(state)` (nested at `/event` — see [`event/README.md`](./event/README.md))
  - `projects::router(state)` (nested at `/projects` — see [`projects/README.md`](./projects/README.md))
  - `showcase::router(state)` (nested at `/showcase` — see [`showcase/README.md`](./showcase/README.md))
  - `sponsor::router(state)` (nested at `/sponsor` — see [`sponsor/README.md`](./sponsor/README.md))
  - `sponsors::router(state)` (nested at `/sponsors` — see [`sponsors/README.md`](./sponsors/README.md))
  - `teams::router(state)` (nested at `/teams` — see [`teams/README.md`](./teams/README.md))
  - `tracks::router(state)` (nested at `/tracks` — see [`tracks/README.md`](./tracks/README.md))
  - `users::router(state)` (nested at `/users` — see [`users/README.md`](./users/README.md))
  - `admin::router(state)` (nested at `/admin` — see [`admin/README.md`](./admin/README.md))
- **Mounted separately by**: `src/routes/mod.rs` — `v1::media::router(&state)` at `/api/v1/media` (dedicated `6 MiB`/`52 MiB` limits — see [`media/README.md`](./media/README.md)).
- **Mounted by**: `src/routes/mod.rs` via `.nest("/api/v1", v1::router(&state))`.

---

## Route Modules

### 1. Root Route (`src/routes/v1/root.rs`)

- **Function**: `pub fn router() -> Router<AppState>`
- **Takes**: No arguments (`()`).
- **Returns**: `axum::Router<AppState>`
- **Registered Route**:
  - **Method & Path**: `GET /`
  - **Full Reachable URLs**:
    - `GET /` (merged directly in `create_router()`)
    - `GET /api/v1` (nested via `v1::router()`)
  - **Handler Called**: `crate::handlers::v1::root::root_handler`
  - **Expected Request**: No path params, query params, or body.
  - **Response**: `200 OK` (`text/plain; charset=utf-8`), body: `"Root Handler"`.

---

### 2. Health Check Route (`src/routes/v1/health.rs`)

- **Function**: `pub fn router() -> Router<AppState>`
- **Takes**: No arguments (`()`).
- **Returns**: `axum::Router<AppState>`
- **Registered Route**:
  - **Method & Path**: `GET /health`
  - **Full Reachable URLs**:
    - `GET /health` (merged directly in `create_router()`)
    - `GET /api/v1/health` (nested via `v1::router()`)
  - **Handler Called**: `crate::handlers::v1::health::health_handler`
  - **Expected Request**: No path params, query params, or body.
  - **Response**: `200 OK` (`application/json`) with `{"status": "ok", "database": "connected"}`, or `503 Service Unavailable` with `{"status": "error", "database": "disconnected"}`.

---

## Adding a New v1 Route

1. Create the handler in `src/handlers/v1/<resource>.rs` and export it in `src/handlers/v1/mod.rs`.
2. Create `src/routes/v1/<resource>.rs` with `pub fn router() -> Router` mapping HTTP methods/paths to the handler(s).
3. Export `pub mod <resource>;` in `src/routes/v1/mod.rs`.
4. Merge or nest it inside `v1::router()` in `src/routes/v1/mod.rs`:
   - Use `.merge(<resource>::router())` if `<resource>::router()` defines full paths (e.g. `/projects`).
   - Use `.nest("/<resource>", <resource>::router())` if `<resource>::router()` defines relative paths (e.g. `/`, `/{id}`).
5. Document the route's function signature, mounted paths, handler called, expected request, and response in this file.
