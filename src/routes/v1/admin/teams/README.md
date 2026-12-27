# Admin Team Routes (`src/routes/v1/admin/teams/`)

All routes require `OC` or root `ADMIN` and inherit `Cache-Control: no-store`.

| File | Route | Middleware |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `GET /api/v1/admin/teams` | `require_oc_or_admin_middleware` |
| [`get.rs`](./get.rs) | `GET /api/v1/admin/teams/{team_id}` | `require_oc_or_admin_middleware` |
