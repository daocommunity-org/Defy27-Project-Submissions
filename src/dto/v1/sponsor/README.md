# Sponsor Portal DTOs (`src/dto/v1/sponsor/`)

Request query and response DTOs for `/api/v1/sponsor/projects*`.

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`list_projects_query.rs`](./list_projects_query.rs) | `ListSponsorProjectsQuery` | Paginated query filters (`appliedToUs`, `trackId`, `mainTrackId`, `chain`, `q`). |
| [`project_summary_dto.rs`](./project_summary_dto.rs) | `SponsorProjectSummaryDto` | Submitted project summary with caller-org-scoped `mySponsorApplications`. |
| [`project_detail_dto.rs`](./project_detail_dto.rs) | `SponsorProjectDetailDto` | Full submitted project detail (no member emails, no competitor apps). |
| [`list_projects_response.rs`](./list_projects_response.rs) | `ListSponsorProjectsResponse` | Paginated response wrapper. |
