# Services (`src/services/`)

Business logic layer cleanly split between version-agnostic shared services and versioned API services.

## Subfolders

- [`common/`](./common/README.md) — Shared `audit`, `auth` (`reverify_actor_role`), and offline `bootstrap` services.
- [`v1/`](./v1/README.md) — API v1 services mirroring `routes/v1`, `handlers/v1`, and `dto/v1`.
