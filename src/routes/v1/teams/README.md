# Team Routes (`src/routes/v1/teams/`)

All routes require `PARTICIPANT` role and emit `Cache-Control: no-store`.

| File | Route | Middleware |
| :--- | :--- | :--- |
| [`get_me.rs`](./get_me.rs) | `GET /api/v1/teams/me` | `require_participant_middleware` |
| [`create.rs`](./create.rs) | `POST /api/v1/teams` | `require_participant_middleware`, `require_csrf_middleware`, `64 KiB` limit |
| [`join.rs`](./join.rs) | `POST /api/v1/teams/join` | `require_participant_middleware`, `require_csrf_middleware`, `64 KiB` limit |
| [`update.rs`](./update.rs) | `PATCH /api/v1/teams/{team_id}` | `require_participant_middleware`, `require_csrf_middleware`, `64 KiB` limit |
| [`leave.rs`](./leave.rs) | `POST /api/v1/teams/leave` | `require_participant_middleware`, `require_csrf_middleware`, `4 KiB` limit |
| [`disband.rs`](./disband.rs) | `DELETE /api/v1/teams/{team_id}` | `require_participant_middleware`, `require_csrf_middleware`, `4 KiB` limit |
| [`remove_member.rs`](./remove_member.rs) | `DELETE /api/v1/teams/{team_id}/members/{user_id}` | `require_participant_middleware`, `require_csrf_middleware`, `4 KiB` limit |
