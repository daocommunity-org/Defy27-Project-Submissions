# Admin Team Services (`src/services/v1/admin/teams/`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_admin_teams` | Paginated full team listing (zero-N+1 batch member load) for `OC` and root `ADMIN` |
| [`get.rs`](./get.rs) | `get_admin_team` | Single full team detail for `OC` and root `ADMIN` |
