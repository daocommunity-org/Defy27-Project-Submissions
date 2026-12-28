# Repositories (`src/repositories/`)

Database access layer encapsulating SeaORM queries and mutations.

## Subfolders

- [`auth/`](./auth/README.md) — Repositories for `oauth_login_attempts`, `admin_login_allowlist`, `allowlist`, `users`, `identities`, and `sessions`.
- [`audit/`](./audit/README.md) — Append-only `audit_logs` repository.
- [`event/`](./event/README.md) — Singleton `event_settings` repository and advisory lock.
- [`sponsors/`](./sponsors/README.md) — Simplified sponsor organizations (`sponsors`) repository.
- [`teams/`](./teams/README.md) — `teams` and `team_members` repository (incl. zero-N+1 batch member loading and OC/Admin search).
- [`tracks/`](./tracks/README.md) — `tracks` and `track_prizes` repository (incl. zero-N+1 batch sponsor/prize loading and search).
- [`projects/`](./projects/README.md) — `projects` and `project_sponsor_applications` repository (`FOR UPDATE` locking and replace helpers).
