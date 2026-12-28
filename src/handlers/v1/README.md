# API v1 Handlers (`src/handlers/v1/`)

All HTTP request handlers for API version `v1`. Registered and re-exported by `src/handlers/v1/mod.rs` (`pub mod admin;`, `pub mod auth;`, `pub mod event;`, `pub mod health;`, `pub mod media;`, `pub mod projects;`, `pub mod root;`, `pub mod showcase;`, `pub mod sponsor;`, `pub mod sponsors;`, `pub mod teams;`, `pub mod tracks;`, `pub mod users;`). See [`auth/README.md`](./auth/README.md), [`event/README.md`](./event/README.md), [`media/README.md`](./media/README.md), [`projects/README.md`](./projects/README.md), [`showcase/README.md`](./showcase/README.md), [`sponsor/README.md`](./sponsor/README.md), [`sponsors/README.md`](./sponsors/README.md), [`teams/README.md`](./teams/README.md), [`tracks/README.md`](./tracks/README.md), [`users/README.md`](./users/README.md), and [`admin/README.md`](./admin/README.md).

---

## 1. Root Handler

- **File**: [`src/handlers/v1/root.rs`](./root.rs)
- **Function**: `pub async fn root_handler() -> &'static str`
- **Called by**: [`src/routes/v1/root.rs`](../../routes/v1/root.rs) on `GET /` (mounted at `/` and `/api/v1`).

### Request Expectations
- **HTTP Method**: `GET`
- **Path Parameters**: None
- **Query Parameters**: None
- **Headers**: None required
- **Request Body**: None

### Response Output
- **Status Code**: `200 OK` (default for `&'static str` in Axum)
- **Content-Type**: `text/plain; charset=utf-8`
- **Return Type**: `&'static str`
- **Body**:
  ```text
  Root Handler
  ```

---

## 2. Health Check Handler

- **File**: [`src/handlers/v1/health.rs`](./health.rs)
- **Function**: `pub async fn health_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>)`
- **Called by**: [`src/routes/v1/health.rs`](../../routes/v1/health.rs) on `GET /health` (mounted at `/health` and `/api/v1/health`).

### Request Expectations
- **HTTP Method**: `GET`
- **Path Parameters**: None
- **Query Parameters**: None
- **Headers**: None required
- **Request Body**: None
- **Extracted State**: `State(state): State<AppState>` (uses `state.db.ping().await`)

### Response Output
- **Status Code**: `200 OK` when the database ping succeeds, `503 Service Unavailable` when it fails
- **Content-Type**: `application/json`
- **Return Type**: `(StatusCode, Json<serde_json::Value>)`
- **Body (healthy)**:
  ```json
  {
    "status": "ok",
    "database": "connected"
  }
  ```
- **Body (unhealthy)**:
  ```json
  {
    "status": "error",
    "database": "disconnected"
  }
  ```
