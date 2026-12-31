# Admin Team Handlers (`src/handlers/v1/admin/teams/`)

| File | Handler | Purpose |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_admin_teams_handler` | `GET /api/v1/admin/teams` |
| [`get.rs`](./get.rs) | `get_admin_team_handler` | `GET /api/v1/admin/teams/{team_id}` |
| [`transfer_leader.rs`](./transfer_leader.rs) | `admin_transfer_team_leader_handler` | `POST /api/v1/admin/teams/{team_id}/transfer-leader` |
| [`disband.rs`](./disband.rs) | `admin_disband_team_handler` | `DELETE /api/v1/admin/teams/{team_id}` |
