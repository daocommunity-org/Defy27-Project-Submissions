# Admin DTOs (`src/dto/v1/admin/`)

Request and response DTOs for `/api/v1/admin/sponsors`, `/api/v1/admin/access`, `/api/v1/admin/event`, and `/api/v1/admin/teams`. Shared DTOs (`PaginationDto`, `ReasonRequest`) live in [`../common/`](../common/README.md), and `deserialize_nullable_option` lives in [`../../../utils/serde/`](../../../utils/serde/README.md).

## Contents

- [`mod.rs`](./mod.rs) — Lean re-exports (`access`, `event`, `sponsors`, `teams`).
- [`event/`](./event/README.md) — `AdminEventSettingsDto`, `UpdateEventSettingsRequest`.
- [`teams/`](./teams/README.md) — `AdminTeamDto`, `ListAdminTeamsQuery`, `ListAdminTeamsResponse`.
- [`sponsors/`](./sponsors/README.md) — `SponsorDto`, `ListSponsorsQuery`, `ListSponsorsResponse`, `CreateSponsorRequest`, `UpdateSponsorRequest`.
- [`access/`](./access/README.md) — `AccessEntryDto`, `AccessStatusFilter`, `ListAccessQuery`, `ListAccessResponse`, `CreateAccessRequest`, `ImportAccessRequest`, `ImportAccessResponse`, `ImportCounts`, `ImportOutcome`, `ImportRowResult`, `UpdateAccessEmailRequest`, `UpdateAccessRoleRequest`.
