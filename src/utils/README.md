# Utils (`src/utils/`)

Shared version-agnostic utilities across the entire crate.

## Subfolders

- [`auth/`](./auth/README.md) — OAuth cryptography, cookie builders, and Google OIDC verification.
- [`db/`](./db/README.md) — PostgreSQL / SeaORM connection pool, `ILIKE` escaper, and unique-violation detection.
- [`serde/`](./serde/README.md) — Reusable Serde deserialization helpers (`deserialize_nullable_option`).
- [`storage/`](./storage/README.md) — S3/R2-compatible object storage client and strict magic-byte media validation.
- [`teams/`](./teams/README.md) — Cryptographically random team join-code generator.
- [`projects/`](./projects/README.md) — Stable lowercase kebab-case project slug generator.
- [`rate_limit/`](./rate_limit/README.md) — Bounded-memory, venue-safe in-memory token-bucket rate limiter.
- [`validation/`](./validation/README.md) — Reusable URL, YouTube, Drive, tag-list, pagination, and role/sponsor validators.
