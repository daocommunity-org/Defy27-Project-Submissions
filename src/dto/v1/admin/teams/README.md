# Admin Team DTOs (`src/dto/v1/admin/teams/`)

| File | Item | Purpose |
| :--- | :--- | :--- |
| [`admin_team_dto.rs`](./admin_team_dto.rs) | `AdminTeamDto` | Full team view for OC/ADMIN (always includes `joinCode`, `members[]`, and audit columns) |
| [`list_admin_teams_query.rs`](./list_admin_teams_query.rs) | `ListAdminTeamsQuery` | Paginated query (`q`, `minMembers`, `maxMembers`, `validSize`, `page`, `limit`) |
| [`list_admin_teams_response.rs`](./list_admin_teams_response.rs) | `ListAdminTeamsResponse` | Paginated response wrapping `items: Vec<AdminTeamDto>` and `PaginationDto` |
| [`admin_transfer_leader_request.rs`](./admin_transfer_leader_request.rs) | `AdminTransferLeaderRequest` | Payload for emergency root `ADMIN` leadership transfer (`newLeaderId`, `reason`) |
