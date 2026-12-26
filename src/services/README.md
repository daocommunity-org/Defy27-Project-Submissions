# Services (`src/services/`)

Business logic and transaction orchestration layer.

## Subfolders

- [`auth/`](./auth/README.md) — Google OAuth, allowlist verification, transactional `reverify_actor_role`, CSRF rotation, and session logout services.
- [`audit/`](./audit/README.md) — `record_audit` append-only audit log writer.
- [`admin/`](./admin/README.md) — Offline `bootstrap_admin`, simplified `sponsors` CRUD, and role-scoped `access` allowlist management.
