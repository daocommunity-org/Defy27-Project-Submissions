# Migration SQL Files (`src/migrations/sql/`)

Plain PostgreSQL migration scripts embedded into Rust migrations with `include_str!`.

| File | Direction | Executed By | Summary |
| :--- | :--- | :--- | :--- |
| [`0001_auth_tables.up.sql`](./0001_auth_tables.up.sql) | Up | `m20261213_000001_create_auth_tables::Migration::up` | Creates `platform_role` enum and `users`, `identities`, `event_settings`, `admin_login_allowlist`, `allowlist`, `oauth_login_attempts`, and `sessions` tables plus indexes/constraints |
| [`0001_auth_tables.down.sql`](./0001_auth_tables.down.sql) | Down | `m20261213_000001_create_auth_tables::Migration::down` | Drops all 7 tables in reverse dependency order and drops `platform_role` |
| [`0002_rbac_audit_sponsors.up.sql`](./0002_rbac_audit_sponsors.up.sql) | Up | `m20261226_000002_rbac_audit_sponsors::Migration::up` | Adds standard audit columns (`created_at`/`created_by`/`updated_at`/`updated_by`), renames `allowlist.appointed_by` -> `created_by`, creates simplified `sponsors` table, adds `allowlist.sponsor_id` + `chk_allowlist_sponsor_role`, and creates append-only `audit_logs` |
| [`0002_rbac_audit_sponsors.down.sql`](./0002_rbac_audit_sponsors.down.sql) | Down | `m20261226_000002_rbac_audit_sponsors::Migration::down` | Reverses migration `0002` cleanly in reverse dependency order |
