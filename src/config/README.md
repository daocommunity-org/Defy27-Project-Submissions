# Config (`src/config/`)

Typed application configuration loaded from environment variables (and `.env` locally).

## Files

- [`mod.rs`](./mod.rs) — Defines `Config` and `Config::from_env()`.

## `Config` Struct

| Field | Env Var | Type | Default | Description |
| :--- | :--- | :--- | :--- | :--- |
| `database_url` | `DATABASE_URL` | `String` | *(required)* | PostgreSQL connection URL for SeaORM |
| `host` | `HOST` | `String` | `"0.0.0.0"` | Server bind address |
| `port` | `PORT` | `u16` | `3000` | Server bind port |

## `Config::from_env()`

- **Signature**: `pub fn from_env() -> Self`
- **Behavior**:
  1. Calls `dotenvy::dotenv().ok()` so `.env` is loaded in local dev without failing in production environments where `.env` is absent.
  2. Calls `envy::from_env::<Config>()` to deserialize uppercase environment variables into `Config` (panics if required variables like `DATABASE_URL` are missing or invalid).
