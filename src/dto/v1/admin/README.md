# Admin DTOs (`src/dto/v1/admin/`)

Request and response DTOs for `/api/v1/admin/sponsors` and `/api/v1/admin/access`. All request bodies enforce `#[serde(rename_all = "camelCase", deny_unknown_fields)]`.

## Contents

- [`mod.rs`](./mod.rs) — Lean re-exports.
- [`pagination.rs`](./pagination.rs) — `PaginationDto`.
- [`nullable_string.rs`](./nullable_string.rs) — `deserialize_nullable_option` for `PATCH` omitted vs explicit `null`.
- [`sponsors/`](./sponsors/README.md) — `SponsorDto`, `ListSponsorsQuery`, `ListSponsorsResponse`, `CreateSponsorRequest`, `UpdateSponsorRequest`.
- [`access/`](./access/README.md) — `AccessEntryDto`, `AccessStatusFilter`, `ListAccessQuery`, `ListAccessResponse`, `CreateAccessRequest`, `ImportAccessRequest`, `ImportAccessResponse`, `ImportCounts`, `ImportOutcome`, `ImportRowResult`, `UpdateAccessEmailRequest`, `UpdateAccessRoleRequest`, `ReasonRequest`.
