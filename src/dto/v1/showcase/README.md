# Public Showcase DTOs (`src/dto/v1/showcase/`)

Request query and public-safe response DTOs for `/api/v1/showcase/projects*`.

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`list_projects_query.rs`](./list_projects_query.rs) | `ListShowcaseProjectsQuery` | Paginated query filters (`mainTrackId`, `sponsorTrackId`, `chain`, `winnersOnly`, `q`). |
| [`project_summary_dto.rs`](./project_summary_dto.rs) | `ShowcaseProjectSummaryDto` | Public-safe summary with winner prize badges. |
| [`project_detail_dto.rs`](./project_detail_dto.rs) | `ShowcaseProjectDetailDto` | Public detail (omits emails, join codes, sponsor feedback, DQ reasons). |
| [`list_projects_response.rs`](./list_projects_response.rs) | `ListShowcaseProjectsResponse` | Paginated response wrapper. |
