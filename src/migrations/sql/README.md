# Migration SQL Files (`src/migrations/sql/`)

Plain PostgreSQL migration scripts embedded into Rust migrations with `include_str!`.

| File | Direction | Executed By | Summary |
| :--- | :--- | :--- | :--- |
| [`0001_auth_tables.up.sql`](./0001_auth_tables.up.sql) | Up | `m20261213_000001_create_auth_tables::Migration::up` | Creates `platform_role` enum and `users`, `identities`, `event_settings`, `admin_login_allowlist`, `allowlist`, `oauth_login_attempts`, and `sessions` tables plus indexes/constraints |
| [`0001_auth_tables.down.sql`](./0001_auth_tables.down.sql) | Down | `m20261213_000001_create_auth_tables::Migration::down` | Drops all 7 tables in reverse dependency order and drops `platform_role` |
| [`0002_rbac_audit_sponsors.up.sql`](./0002_rbac_audit_sponsors.up.sql) | Up | `m20261226_000002_rbac_audit_sponsors::Migration::up` | Adds standard audit columns (`created_at`/`created_by`/`updated_at`/`updated_by`), renames `allowlist.appointed_by` -> `created_by`, creates simplified `sponsors` table, adds `allowlist.sponsor_id` + `chk_allowlist_sponsor_role`, and creates append-only `audit_logs` |
| [`0002_rbac_audit_sponsors.down.sql`](./0002_rbac_audit_sponsors.down.sql) | Down | `m20261226_000002_rbac_audit_sponsors::Migration::down` | Reverses migration `0002` cleanly in reverse dependency order |
| [`0003_event_settings_constraints.up.sql`](./0003_event_settings_constraints.up.sql) | Up | `m20261226_000003_event_settings_constraints::Migration::up` | Backfills `showcase_release_at = end_at` if null, sets `showcase_release_at NOT NULL`, enforces `showcase_release_at >= end_at`, sets team-size defaults (`min=4`, `max=6`, cap `<= 20`), and adds string length checks |
| [`0003_event_settings_constraints.down.sql`](./0003_event_settings_constraints.down.sql) | Down | `m20261226_000003_event_settings_constraints::Migration::down` | Reverses migration `0003` constraints, defaults, and `NOT NULL` cleanly |
| [`0004_teams_tables.up.sql`](./0004_teams_tables.up.sql) | Up | `m20261228_000004_create_teams_tables::Migration::up` | Creates `teams` and `team_members` tables with unique name/join-code/user-membership constraints and standard audit columns |
| [`0004_teams_tables.down.sql`](./0004_teams_tables.down.sql) | Down | `m20261228_000004_create_teams_tables::Migration::down` | Drops `team_members` and `teams` in reverse dependency order |
| [`0005_tracks_and_prizes.up.sql`](./0005_tracks_and_prizes.up.sql) | Up | `m20261228_000005_create_tracks_and_prizes::Migration::up` | Creates `track_kind` enum, `tracks` (`MAIN`/`SPONSOR` + `chk_tracks_kind_sponsor`), and `track_prizes` (`prize_name`, string `prize`, cascade delete) with audit columns |
| [`0005_tracks_and_prizes.down.sql`](./0005_tracks_and_prizes.down.sql) | Down | `m20261228_000005_create_tracks_and_prizes::Migration::down` | Drops `track_prizes`, `tracks`, and `track_kind` in reverse dependency order |
| [`0006_projects_and_submissions.up.sql`](./0006_projects_and_submissions.up.sql) | Up | `m20261228_000006_create_projects_tables::Migration::up` | Creates `project_status`, `deployment_network`, `projects` (multi-step draft + submission fields), and `project_sponsor_applications` with audit columns |
| [`0006_projects_and_submissions.down.sql`](./0006_projects_and_submissions.down.sql) | Down | `m20261228_000006_create_projects_tables::Migration::down` | Drops `project_sponsor_applications`, `projects`, `deployment_network`, and `project_status` |
| [`0007_project_awards.up.sql`](./0007_project_awards.up.sql) | Up | `m20261228_000007_create_project_awards::Migration::up` | Creates `project_awards` join table with `UNIQUE (project_id, prize_id)`, indexes, and standard audit columns |
| [`0007_project_awards.down.sql`](./0007_project_awards.down.sql) | Down | `m20261228_000007_create_project_awards::Migration::down` | Drops `project_awards` |
