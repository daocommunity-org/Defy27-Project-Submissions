# API v1 Services (`src/services/v1/`)

Versioned business logic mirroring `routes/v1/`, `handlers/v1/`, and `dto/v1/`.

## Subfolders

- [`auth/`](./auth/README.md) — Google OAuth start/callback, CSRF rotation, logout, and logout-all.
- [`event/`](./event/README.md) — Public event settings read service.
- [`media/`](./media/README.md) — Magic-byte-validated R2/S3 image and video upload service.
- [`admin/`](./admin/README.md) — Simplified sponsor organizations, allowlist management, and event settings updates.
