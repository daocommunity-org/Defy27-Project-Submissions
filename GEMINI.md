# Gemini Instructions — `project_submission`

## Crate & Stack

- **Crate Name**: `project_submission` (defined in `Cargo.toml`)
- **Language / Edition**: Rust (Edition 2024)
- **Web Framework**: Axum (`axum = "0.8.9"`) on Tokio (`tokio = "1.54.1"`)
- **Database / ORM**: SeaORM (`sea-orm = "2.0.4"`, PostgreSQL via `sqlx-postgres`)
- **Auth / OIDC**: `openidconnect = "4.1.0"` (Google OIDC discovery & ID token verification)
- **Validation & Serialization**: `serde`, `serde_json`, `validator`

## Architecture & Conventions

### 1. Layered Architecture & Separation of Concerns
- **Layer flow**: `routes -> handlers -> services -> repositories -> models` (with `dto`, `errors`, `middleware`, and `utils` supporting across layers).
- **Strict one item / one function per file (even if 10 lines)**:
  - Every `enum`, every DTO/model `struct` (+ its `impl`), and every standalone function MUST live in its own dedicated file inside a `<module_name>/mod.rs` folder — even small 10-line helpers.
  - Keep `mod.rs` lean: ONLY `pub mod ...;` declarations and `pub use ...;` re-exports — zero logic, structs, enums, or DB queries in `mod.rs`.
  - Example:
    - `src/errors/` -> `mod.rs`, `app_error.rs`, `field_error.rs`, `into_response.rs`
    - `src/dto/v1/auth/` -> `mod.rs`, `google_callback_query.rs`, `user_dto.rs`, `me_response.rs`, `csrf_response.rs`
    - `src/repositories/auth/users/` -> `mod.rs`, `find_by_id.rs`, `find_by_email.rs`, `insert.rs`, `update.rs`
    - `src/services/auth/` -> `mod.rs`, `google_start.rs`, `google_callback.rs`, `csrf.rs`, `logout.rs`, `logout_all.rs`
  - Each endpoint handler MUST live in its own dedicated file under `src/handlers/v<N>/<resource>.rs` (or `src/handlers/v<N>/<domain>/<action>.rs`).
  - Each route definition MUST live in its own dedicated file under `src/routes/v<N>/<resource>.rs`, exposing `pub fn router() -> Router<AppState>`.
- **Thin handlers, isolated DB/business logic**:
  - Handlers only extract HTTP inputs (`State`, `AuthContext`, `ValidatedJson<T>`, `Query`, `Path`, `CookieJar`), call `services::*`, and return `AppResult<impl IntoResponse>`.
  - Services (`src/services/`) own business logic, transactions, and domain rules.
  - Repositories (`src/repositories/`) own SeaORM queries and mutations.
  - DTOs (`src/dto/v<N>/`) own request/response structs (`#[serde(rename_all = "camelCase")]`, `#[serde(deny_unknown_fields)]` + `validator::Validate` for write payloads).
  - Routes only map HTTP methods/paths to handler functions.

### 2. Error Handling & Payload Validation
- **Centralized Error Type (`src/errors/mod.rs`)**: All fallible handlers and services MUST return `AppResult<T>` (`Result<T, AppError>`). `AppError` implements `IntoResponse` and emits the uniform JSON envelope:
  `{"error":{"code":"...","message":"...","fields":[...]}}` (never leaking raw SQL/internal errors).
- **Custom Payload Validator (`src/middleware/validate.rs`)**: Use `ValidatedJson<T>` instead of raw `axum::Json<T>` on validated write endpoints:
  - Deserialization / unknown-field rejections -> `400 BAD_REQUEST`
  - `validator::Validate` failures -> `422 VALIDATION_FAILED` with structured `fields[]` (`path`, `code`, `message`).

### 3. Versioned Router Composition
- **Per-version aggregation**: `src/routes/v1/mod.rs` exports all v1 route modules and merges/nests them into `pub fn router() -> Router<AppState>`.
- **Top-level composition**: `src/routes/mod.rs` exports `pub fn create_router(state: AppState) -> Router`, which merges top-level endpoints (e.g. `/` and `/health`), nests versioned routers (e.g. `.nest("/api/v1", v1::router())`, and future `.nest("/api/v2", v2::router())`, `/api/v3`, etc.), and attaches `.with_state(state)`.
- **Clean entrypoint**: `src/main.rs` should stay minimal — load `Config::from_env()`, connect DB, run `Migrator::up(&db, None)`, build `AppState`, call `create_router(state)`, bind `TcpListener`, and call `axum::serve(listener, app)`. Do not add extra middleware/tracing/logging setup to `main.rs` unless explicitly requested.

### 4. Documentation Standards
- **Rustdoc**: Every module (`//!`) and every public item/function (`///`) under `src/` MUST have clear doc comments.
- **Folder `README.md` files**: Maintain detailed `README.md` files in **every** subfolder under `src/` (and `tests/README.md`) and update them whenever you add or modify code in that subfolder, documenting:
  - Exact file paths and public function/struct signatures
  - What each module/route/handler expects (env vars, parameters, headers, body, state)
  - What it returns (types, status codes, `Content-Type`, exact response body)
  - Which functions/handlers it calls and any reachable URLs

### 5. Testing Standards & Test Architecture
- **Standard Cargo integration layout (`tests/`)**:
  - Keep shared test utilities under `tests/common/` with a lean `mod.rs` and one concern per file (`config.rs`, `db.rs`, `http.rs`, `fixtures.rs`).
  - Split tests into focused, domain-scoped integration suites (`errors_and_validation.rs`, `auth_utils.rs`, `auth_repositories.rs`, `api_routes.rs`) alongside targeted unit tests where appropriate.
- **Strict database test isolation**:
  - Repository tests MUST run inside rolled-back SeaORM transactions (`db.begin()` ... `txn.rollback()`) so no test data persists.
  - Full-router HTTP tests MUST use unique UUID-scoped fixtures with explicit teardown (`cleanup`) in reverse FK order so local dev data is never mutated.
- **Test Integrity Rule**:
  - Never weaken assertions, hardcode behavior, or bend production code just to satisfy a failing test.
  - When a test fails, diagnose the root cause first: modify production code ONLY when the production logic is genuinely buggy/incorrect, and modify a test ONLY when the test's expectation or setup is logically wrong.
- **Keep CI/CD green at all times**:
  - Every check must pass: `rustfmt`, `clippy -D warnings`, `cargo check`, `cargo test`, `rustdoc -D warnings`, `markdownlint`, relative link check, and `cargo-audit`.

### 6. Current Endpoints (v1)
- `GET /` and `GET /api/v1` -> `crate::handlers::v1::root::root_handler` -> `200 OK` (`text/plain`), `"Root Handler"`
- `GET /health` and `GET /api/v1/health` -> `crate::handlers::v1::health::health_handler` -> `200 OK` (`application/json`), `{"status":"ok","database":"connected"}` (or `503 Service Unavailable` if DB ping fails)
- `GET /api/v1/auth/google/start` -> `crate::handlers::v1::auth::google_start::google_start_handler` -> `302 Found` to Google OIDC + `oauth_bind` cookie (or `503 Service Unavailable` if OAuth is unconfigured/unavailable)
- `GET /api/v1/auth/google/callback` -> `crate::handlers::v1::auth::google_callback::google_callback_handler` -> `303 See Other` to `<FRONTEND_ORIGIN>/<role>` + session cookie (or `/login?error=ACCESS_DENIED|LOGIN_FAILED`)
- `GET /api/v1/auth/me` -> `crate::handlers::v1::auth::me::me_handler` -> `200 OK` (`application/json`), `MeResponse` (`user`, `role`) (or `401 UNAUTHENTICATED`)
- `GET /api/v1/auth/csrf` -> `crate::handlers::v1::auth::csrf::csrf_handler` -> `200 OK` (`application/json`), `CsrfResponse` (`csrfToken`) (or `401 UNAUTHENTICATED`)
- `POST /api/v1/auth/logout` -> `crate::handlers::v1::auth::logout::logout_handler` -> `204 No Content` (revokes current session & clears cookie; requires CSRF + Origin)
- `POST /api/v1/auth/logout-all` -> `crate::handlers::v1::auth::logout_all::logout_all_handler` -> `204 No Content` (revokes all user sessions & clears cookie; requires CSRF + Origin)

## Verification

Before finishing any code or documentation change, run:
```bash
cargo fmt --all -- --check && \
cargo clippy --workspace --all-targets --all-features -- -D warnings && \
cargo check --workspace --all-targets --all-features && \
cargo test --workspace --all-targets --all-features && \
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
```
Ensure zero errors and zero compiler/clippy/doc warnings.
