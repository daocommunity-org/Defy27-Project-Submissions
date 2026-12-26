# Routes (`src/routes/`)

Top-level HTTP routing layer for the `project_submission` crate. Composes all versioned API routers into a single Axum `Router` consumed by `src/main.rs`.

## Request Flow

```text
src/main.rs
  └─ project_submission::routes::create_router(state)   [src/routes/mod.rs]
       ├─ .merge(v1::root::router())                    -> GET /
       ├─ .merge(v1::health::router())                  -> GET /health
       ├─ .nest("/api/v1", v1::router(&state))          [src/routes/v1/mod.rs]
       │    ├─ .merge(root::router())                   -> GET /api/v1
       │    ├─ .merge(health::router())                 -> GET /api/v1/health
       │    └─ .nest("/auth", auth::router(&state))     -> /api/v1/auth/*
       └─ apply_http_layers(router, state)              [src/middleware/http/apply_layers.rs]
```

## Module Entry (`src/routes/mod.rs`)

- **Exports**:
  - `pub mod v1;` — API v1 route module ([`v1/README.md`](./v1/README.md))
  - `pub fn create_router(state: AppState) -> Router`
- **What `create_router(state)` takes**: `state: AppState` (containing the SeaORM `DatabaseConnection` and `Config`).
- **What `create_router(state)` returns**: `axum::Router` with `AppState` attached via `.with_state(state)` and wrapped with `apply_http_layers(router, state)` (`tower::ServiceBuilder` + `tower-http` stack + `format_error_response`).
- **What `create_router(state)` calls**:
  1. `v1::root::router()` — merged at `/` so root requests hit `GET /`.
  2. `v1::health::router()` — merged at `/` so health probes hit `GET /health`.
  3. `v1::router()` — nested under `/api/v1` so all v1 routes are available under `/api/v1/*`.
- **Usage in `src/main.rs`**:
  ```rust
  let config = Config::from_env();
  let db = connect_db(&config.database_url).await;
  let state = AppState::new(db, config);

  let app = create_router(state);
  let listener = TcpListener::bind(&addr).await.unwrap();
  axum::serve(listener, app).await.unwrap();
  ```

## Adding a New API Version (`v2`, `v3`, ...)

1. Create `src/routes/v2/` with per-resource route files and `src/routes/v2/mod.rs` exposing `pub fn router(state: &AppState) -> Router<AppState>`.
2. Export `pub mod v2;` in `src/routes/mod.rs`.
3. Mount it inside `create_router(state)`:
   ```rust
   pub fn create_router(state: AppState) -> Router {
       let router = Router::new()
           .merge(v1::root::router())
           .merge(v1::health::router())
           .nest("/api/v1", v1::router(&state))
           .nest("/api/v2", v2::router(&state))
           .with_state(state.clone());

       apply_http_layers(router, state)
   }
   ```
4. Document the new version's endpoints in `src/routes/v2/README.md`.
