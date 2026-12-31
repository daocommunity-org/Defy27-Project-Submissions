# Team Handlers (`src/handlers/v1/teams/`)

| File | Handler | Purpose |
| :--- | :--- | :--- |
| [`create.rs`](./create.rs) | `create_team_handler` | `POST /api/v1/teams` |
| [`get_me.rs`](./get_me.rs) | `get_my_team_handler` | `GET /api/v1/teams/me` |
| [`join.rs`](./join.rs) | `join_team_handler` | `POST /api/v1/teams/join` |
| [`leave.rs`](./leave.rs) | `leave_team_handler` | `POST /api/v1/teams/leave` |
| [`update.rs`](./update.rs) | `update_team_handler` | `PATCH /api/v1/teams/{team_id}` |
| [`remove_member.rs`](./remove_member.rs) | `remove_team_member_handler` | `DELETE /api/v1/teams/{team_id}/members/{user_id}` |
| [`disband.rs`](./disband.rs) | `disband_team_handler` | `DELETE /api/v1/teams/{team_id}` |
