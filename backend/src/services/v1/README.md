# API v1 Services (`src/services/v1/`)

Versioned business logic mirroring `routes/v1/`, `handlers/v1/`, and `dto/v1/`.

## Subfolders

- [`auth/`](./auth/README.md) — Google OAuth start/callback, CSRF rotation, logout, and logout-all.
- [`event/`](./event/README.md) — Public event settings read service.
- [`media/`](./media/README.md) — Magic-byte-validated R2/S3 image and video upload service.
- [`projects/`](./projects/README.md) — Multi-step project draft saving, optimistic concurrency, readiness checks, submission, and shared batch hydration.
- [`showcase/`](./showcase/README.md) — Public showcase read services gated by `assert_showcase_open`.
- [`sponsor/`](./sponsor/README.md) — Sponsor portal services with SQL-scoped application isolation, stats, and CSV export.
- [`sponsors/`](./sponsors/README.md) — Public sponsor directory services.
- [`teams/`](./teams/README.md) — Participant team CRUD, join-code rotation, and leadership transfer services.
- [`tracks/`](./tracks/README.md) — Public paginated track listing and single-track lookup services.
- [`users/`](./users/README.md) — Profile reads, self-update (`FOR UPDATE` + audit log), and public-safe lookup services.
- [`admin/`](./admin/README.md) — Simplified sponsor organizations, allowlist management, event settings, full team visibility, and track/prize management.
