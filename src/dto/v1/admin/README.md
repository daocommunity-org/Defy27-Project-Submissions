# Admin DTOs (`src/dto/v1/admin/`)

Request and response DTOs for `/api/v1/admin/sponsors`, `/api/v1/admin/access`, `/api/v1/admin/event`, `/api/v1/admin/teams`, and `/api/v1/admin/tracks`. Shared DTOs (`PaginationDto`, `ReasonRequest`) live in [`../common/`](../common/README.md), and `deserialize_nullable_option` / `deserialize_nullable_uuid` live in [`../../../utils/serde/`](../../../utils/serde/README.md).

## Contents

- [`mod.rs`](./mod.rs) — Lean re-exports (`access`, `event`, `projects`, `sponsors`, `teams`, `tracks`).
- [`event/`](./event/README.md) — `AdminEventSettingsDto`, `UpdateEventSettingsRequest`.
- [`projects/`](./projects/README.md) — `AdminProjectSummaryDto`, `AdminProjectDetailDto`, `ListAdminProjectsQuery`, `ListAdminProjectsResponse`, `AwardProjectRequest`.
- [`teams/`](./teams/README.md) — `AdminTeamDto`, `ListAdminTeamsQuery`, `ListAdminTeamsResponse`.
- [`tracks/`](./tracks/README.md) — `CreateTrackRequest`, `UpdateTrackRequest`, `CreateTrackPrizeRequest`, `UpdateTrackPrizeRequest`.
- [`sponsors/`](./sponsors/README.md) — `SponsorDto`, `ListSponsorsQuery`, `ListSponsorsResponse`, `CreateSponsorRequest`, `UpdateSponsorRequest`.
- [`access/`](./access/README.md) — `AccessEntryDto`, `AccessStatusFilter`, `ListAccessQuery`, `ListAccessResponse`, `CreateAccessRequest`, `ImportAccessRequest`, `ImportAccessResponse`, `ImportCounts`, `ImportOutcome`, `ImportRowResult`, `UpdateAccessEmailRequest`, `UpdateAccessRoleRequest`.
