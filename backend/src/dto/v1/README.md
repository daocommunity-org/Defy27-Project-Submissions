# API v1 DTOs (`src/dto/v1/`)

Request and response structs for API `v1`.

## Subfolders

- [`common/`](./common/README.md) — Shared v1 DTOs (`PaginationDto`, `ReasonRequest`).
- [`auth/`](./auth/README.md) — Auth DTOs (`google_callback_query.rs`, `user_dto.rs`, `me_response.rs`, `csrf_response.rs`).
- [`event/`](./event/README.md) — Public event DTOs (`EventPhase`, `EventSettingsDto`).
- [`media/`](./media/README.md) — Media upload DTOs (`MediaUploadResponse`).
- [`projects/`](./projects/README.md) — Multi-step project draft, deployment, sponsor-application, award, and submission DTOs.
- [`showcase/`](./showcase/README.md) — Public showcase query and response DTOs.
- [`sponsor/`](./sponsor/README.md) — Sponsor portal query, stats, CSV export, and response DTOs.
- [`sponsors/`](./sponsors/README.md) — Public sponsor directory query and response DTOs.
- [`teams/`](./teams/README.md) — Participant team DTOs (`TeamMemberDto`, `TeamDetailDto`, `CreateTeamRequest`, `JoinTeamRequest`, `UpdateTeamRequest`).
- [`tracks/`](./tracks/README.md) — Public track and prize DTOs (`TrackSponsorDto`, `TrackPrizeDto`, `TrackDto`, `ListTracksQuery`, `ListTracksResponse`).
- [`users/`](./users/README.md) — User profile DTOs (`SponsorSummaryDto`, `MyProfileDto`, `PublicProfileDto`, `UpdateMyProfileRequest`).
- [`admin/`](./admin/README.md) — Admin DTOs (`sponsors/`, `access/`, `event/`, `teams/`, `tracks/`).
