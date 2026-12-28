# Models (`src/models/`)

SeaORM entity models for `project_submission`.

## Files

- [`mod.rs`](./mod.rs) — Exports all entity modules.
- [`enums.rs`](./enums.rs) — `PlatformRole`, `TrackKind`, `ProjectStatus` (`DRAFT`, `SUBMITTED`, `DISQUALIFIED`), and `DeploymentNetwork` (`MAINNET`, `TESTNET`, `LOCALNET`).
- [`event_settings.rs`](./event_settings.rs) — `event_settings` singleton table entity (`start_at`, `end_at`, mandatory `showcase_release_at`, team sizes, rules, audit columns).
- [`users.rs`](./users.rs) — `users` table entity (with `created_at`, `created_by`, `updated_at`, `updated_by`).
- [`identities.rs`](./identities.rs) — `identities` table entity (composite PK `(issuer, subject)`).
- [`admin_login_allowlist.rs`](./admin_login_allowlist.rs) — `admin_login_allowlist` singleton table entity (with audit columns).
- [`allowlist.rs`](./allowlist.rs) — `allowlist` table entity (`PARTICIPANT`, `SPONSOR`, `OC`, optional `sponsor_id` required iff `SPONSOR`, and audit columns).
- [`sponsors.rs`](./sponsors.rs) — `sponsors` simplified organization entity (`name`, optional `logo_url`/`description`/`website_url`, and audit columns).
- [`teams.rs`](./teams.rs) — `teams` table entity (`name`, `join_code`, `leader_id`, and audit columns).
- [`team_members.rs`](./team_members.rs) — `team_members` composite-PK entity (`team_id`, globally unique `user_id`, `joined_at`, and audit columns).
- [`tracks.rs`](./tracks.rs) — `tracks` table entity (`name`, `kind`, `sponsor_id`, `description`, `display_order`, and audit columns).
- [`track_prizes.rs`](./track_prizes.rs) — `track_prizes` table entity (`track_id`, `prize_name`, `prize`, `description`, `display_order`, and audit columns).
- [`projects.rs`](./projects.rs) — `projects` table entity (multi-step draft, `revision`, JSONB media/tech-stack/deployments, lifecycle, and audit columns).
- [`project_sponsor_applications.rs`](./project_sponsor_applications.rs) — `project_sponsor_applications` table entity (integration pitch, code reference URLs, rating `1..=10`, comment, and audit columns).
- [`project_awards.rs`](./project_awards.rs) — `project_awards` join table entity linking awarded `projects` to `track_prizes` with audit columns.
- [`audit_logs.rs`](./audit_logs.rs) — `audit_logs` append-only administrative/security audit trail entity.
- [`oauth_login_attempts.rs`](./oauth_login_attempts.rs) — `oauth_login_attempts` table entity.
- [`sessions.rs`](./sessions.rs) — `sessions` table entity.
