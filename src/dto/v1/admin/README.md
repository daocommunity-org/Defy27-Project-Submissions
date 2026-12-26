# Admin DTOs (`src/dto/v1/admin/`)

Request and response DTOs for `/api/v1/admin/sponsors`, `/api/v1/admin/access`, and `/api/v1/admin/event`. Shared DTOs (`PaginationDto`, `ReasonRequest`) live in [`../common/`](../common/README.md), and `deserialize_nullable_option` lives in [`../../../utils/serde/`](../../../utils/serde/README.md).

## Contents

- [`mod.rs`](./mod.rs) — Lean re-exports (`access`, `event`, `sponsors`).
- [`event/`](./event/README.md) — `AdminEventSettingsDto`, `UpdateEventSettingsRequest`.
- [`sponsors/`](./sponsors/README.md) — `SponsorDto`, `ListSponsorsQuery`, `ListSponsorsResponse`, `CreateSponsorRequest`, `UpdateSponsorRequest`.
- [`access/`](./access/README.md) — `AccessEntryDto`, `AccessStatusFilter`, `ListAccessQuery`, `ListAccessResponse`, `CreateAccessRequest`, `ImportAccessRequest`, `ImportAccessResponse`, `ImportCounts`, `ImportOutcome`, `ImportRowResult`, `UpdateAccessEmailRequest`, `UpdateAccessRoleRequest`.
