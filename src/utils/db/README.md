# Database Utils (`src/utils/db/`)

Database connection helpers using SeaORM (`sea-orm` with `sqlx-postgres`).

## Files

- [`mod.rs`](./mod.rs) — Lean module entry re-exporting `connect_db`, `escape_like_pattern`, and `is_unique_violation`.
- [`connect.rs`](./connect.rs) — Defines `connect_db`.
- [`escape_like.rs`](./escape_like.rs) — Escapes `\`, `%`, and `_` for safe PostgreSQL `ILIKE ... ESCAPE '\'` queries.
- [`is_unique_violation.rs`](./is_unique_violation.rs) — Detects PostgreSQL `SQLSTATE 23505` unique-constraint errors.

## `connect_db`

- **Signature**: `pub async fn connect_db(database_url: &str) -> DatabaseConnection`
- **Takes**: `database_url: &str` — PostgreSQL connection string (from `Config::database_url`).
- **Pool Options**:
  - `max_connections(10)`
  - `min_connections(2)`
  - `connect_timeout(Duration::from_secs(5))`
  - `idle_timeout(Duration::from_secs(300))`
- **Returns**: `sea_orm::DatabaseConnection` (stored on `AppState` and passed into Axum handlers via `State<AppState>`).
