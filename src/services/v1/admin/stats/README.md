# Admin Stats Services (`src/services/v1/admin/stats/`)

Aggregate dashboard business logic for `GET /api/v1/admin/stats`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`get.rs`](./get.rs) | `get_admin_stats` | Computes role-scoped allowlist, team, project, award, and per-track counts. |
