# Admin & OC Project DTOs (`src/dto/v1/admin/projects/`)

Request and response DTOs for `/api/v1/admin/projects*`.

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`list_projects_query.rs`](./list_projects_query.rs) | `ListAdminProjectsQuery` | Paginated query filters (`status`, `mainTrackId`, `sponsorTrackId`, `chain`, `hasAwards`, `q`). |
| [`project_summary_dto.rs`](./project_summary_dto.rs) | `AdminProjectSummaryDto` | Project summary across all statuses. |
| [`project_detail_dto.rs`](./project_detail_dto.rs) | `AdminProjectDetailDto` | Unrestricted detail (member emails, all sponsor apps, awards, audit metadata). |
| [`list_projects_response.rs`](./list_projects_response.rs) | `ListAdminProjectsResponse` | Paginated response wrapper. |
| [`award_project_request.rs`](./award_project_request.rs) | `AwardProjectRequest` | Payload assigning a `prizeId` winner tag. |
