# Admin Team Services (`src/services/v1/admin/teams/`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_admin_teams` | Paginated full team listing (zero-N+1 batch member load) for `OC` and root `ADMIN` |
| [`get.rs`](./get.rs) | `get_admin_team`, `get_admin_team_with_conn` | Single full team detail for `OC` and root `ADMIN` |
| [`transfer_leader.rs`](./transfer_leader.rs) | `admin_transfer_team_leader` | Emergency root `ADMIN` leadership transfer (bypasses event window) |
| [`disband.rs`](./disband.rs) | `admin_disband_team` | Emergency root `ADMIN` force-disband cascading team/project/awards |
