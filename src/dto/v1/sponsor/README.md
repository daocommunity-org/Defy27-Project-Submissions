# Sponsor Portal DTOs (`src/dto/v1/sponsor/`)

Request query and response DTOs for `/api/v1/sponsor/projects*`.

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`list_projects_query.rs`](./list_projects_query.rs) | `ListSponsorProjectsQuery` | Paginated query filters (`appliedToUs`, `trackId`, `mainTrackId`, `chain`, `q`). |
| [`export_projects_query.rs`](./export_projects_query.rs) | `ExportSponsorProjectsQuery` | Filter query for `GET /api/v1/sponsor/projects/export`. |
| [`sponsor_track_stats_dto.rs`](./sponsor_track_stats_dto.rs) | `SponsorTrackStatsDto` | Per-track submitted applicant count and average feedback rating (`1..=10`). |
| [`sponsor_stats_response.rs`](./sponsor_stats_response.rs) | `SponsorStatsResponse` | Summary response for `GET /api/v1/sponsor/stats`. |
| [`project_summary_dto.rs`](./project_summary_dto.rs) | `SponsorProjectSummaryDto` | Submitted project summary with caller-org-scoped `mySponsorApplications`. |
| [`project_detail_dto.rs`](./project_detail_dto.rs) | `SponsorProjectDetailDto` | Full submitted project detail (no member emails, no competitor apps). |
| [`list_projects_response.rs`](./list_projects_response.rs) | `ListSponsorProjectsResponse` | Paginated response wrapper. |
