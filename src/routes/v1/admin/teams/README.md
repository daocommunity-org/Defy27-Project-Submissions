# Admin Team Routes (`src/routes/v1/admin/teams/`)

All read routes require `OC` or root `ADMIN`; write overrides require root `ADMIN` + CSRF and inherit `Cache-Control: no-store`.

| File | Route | Middleware |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `GET /api/v1/admin/teams` | `require_oc_or_admin_middleware` |
| [`get.rs`](./get.rs) | `GET /api/v1/admin/teams/{team_id}` | `require_oc_or_admin_middleware` |
| [`transfer_leader.rs`](./transfer_leader.rs) | `POST /api/v1/admin/teams/{team_id}/transfer-leader` | `require_admin_middleware`, `require_csrf_middleware` |
| [`disband.rs`](./disband.rs) | `DELETE /api/v1/admin/teams/{team_id}` | `require_admin_middleware`, `require_csrf_middleware` |
