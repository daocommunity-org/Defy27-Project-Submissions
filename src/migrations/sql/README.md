# Migration SQL Files (`src/migrations/sql/`)

Plain PostgreSQL migration scripts embedded into Rust migrations with `include_str!`.

| File | Direction | Executed By | Summary |
| :--- | :--- | :--- | :--- |
| [`0001_auth_tables.up.sql`](./0001_auth_tables.up.sql) | Up | `m20261213_000001_create_auth_tables::Migration::up` | Creates `platform_role` enum and `users`, `identities`, `event_settings`, `admin_login_allowlist`, `allowlist`, `oauth_login_attempts`, and `sessions` tables plus indexes/constraints |
| [`0001_auth_tables.down.sql`](./0001_auth_tables.down.sql) | Down | `m20261213_000001_create_auth_tables::Migration::down` | Drops all 7 tables in reverse dependency order and drops `platform_role` |
