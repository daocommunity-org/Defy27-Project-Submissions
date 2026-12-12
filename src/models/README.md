# Models (`src/models/`)

SeaORM entity models for `project_submission`.

## Files

- [`mod.rs`](./mod.rs) — Exports all entity modules.
- [`enums.rs`](./enums.rs) — `PlatformRole` (`PARTICIPANT`, `SPONSOR`, `OC`, `ADMIN`) mapped to PostgreSQL `platform_role`.
- [`users.rs`](./users.rs) — `users` table entity.
- [`identities.rs`](./identities.rs) — `identities` table entity (composite PK `(issuer, subject)`).
- [`admin_login_allowlist.rs`](./admin_login_allowlist.rs) — `admin_login_allowlist` singleton table entity.
- [`allowlist.rs`](./allowlist.rs) — `allowlist` table entity (`PARTICIPANT`, `SPONSOR`, `OC`).
- [`oauth_login_attempts.rs`](./oauth_login_attempts.rs) — `oauth_login_attempts` table entity.
- [`sessions.rs`](./sessions.rs) — `sessions` table entity.
