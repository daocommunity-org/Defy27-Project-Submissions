# Utils (`src/utils/`)

Shared version-agnostic utilities across the entire crate.

## Subfolders

- [`auth/`](./auth/README.md) — OAuth cryptography, cookie builders, and Google OIDC verification.
- [`db/`](./db/README.md) — PostgreSQL / SeaORM connection pool, `ILIKE` escaper, and unique-violation detection.
- [`serde/`](./serde/README.md) — Reusable Serde deserialization helpers (`deserialize_nullable_option`).
- [`validation/`](./validation/README.md) — Reusable URL, pagination, and role/sponsor validators.
