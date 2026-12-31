# Admin CSV Export Services (`src/services/v1/admin/exports/`)

Formula-injection-safe, bounded-batch CSV exporters for `/api/v1/admin/exports/*`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`teams_csv.rs`](./teams_csv.rs) | `export_teams_csv` | Exports matching teams, members, emails, join codes, and size validity. |
| [`projects_csv.rs`](./projects_csv.rs) | `export_projects_csv` | Exports matching projects across all statuses with tracks, links, awards, and status. |
