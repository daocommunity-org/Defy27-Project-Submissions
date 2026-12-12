# Database Utils (`src/utils/db/`)

Database connection helpers using SeaORM (`sea-orm` with `sqlx-postgres`).

## Files

- [`mod.rs`](./mod.rs) — Lean module entry re-exporting `connect::connect_db`.
- [`connect.rs`](./connect.rs) — Defines `connect_db`.

## `connect_db`

- **Signature**: `pub async fn connect_db(database_url: &str) -> DatabaseConnection`
- **Takes**: `database_url: &str` — PostgreSQL connection string (from `Config::database_url`).
- **Pool Options**:
  - `max_connections(10)`
  - `min_connections(2)`
  - `connect_timeout(Duration::from_secs(5))`
  - `idle_timeout(Duration::from_secs(300))`
- **Returns**: `sea_orm::DatabaseConnection` (stored on `AppState` and passed into Axum handlers via `State<AppState>`).
