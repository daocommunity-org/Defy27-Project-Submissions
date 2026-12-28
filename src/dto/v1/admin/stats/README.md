# Admin Stats DTOs (`src/dto/v1/admin/stats/`)

Aggregate dashboard count DTOs for `GET /api/v1/admin/stats`.

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`role_allowlist_stats_dto.rs`](./role_allowlist_stats_dto.rs) | `RoleAllowlistStatsDto` | Active, revoked, and registered counts for one role. |
| [`allowlist_stats_dto.rs`](./allowlist_stats_dto.rs) | `AllowlistStatsDto` | Role-scoped allowlist breakdown (`oc` omitted for `OC`). |
| [`team_stats_dto.rs`](./team_stats_dto.rs) | `TeamStatsDto` | Team count, valid/invalid size breakdown, and total members. |
| [`track_project_count_dto.rs`](./track_project_count_dto.rs) | `TrackProjectCountDto` | Submitted project count per track. |
| [`project_stats_dto.rs`](./project_stats_dto.rs) | `ProjectStatsDto` | Status counts, award total, and per-track breakdown. |
| [`admin_stats_response.rs`](./admin_stats_response.rs) | `AdminStatsResponse` | Top-level response body. |
