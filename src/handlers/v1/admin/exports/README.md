# Admin CSV Export Handlers (`src/handlers/v1/admin/exports/`)

Thin HTTP handlers for `/api/v1/admin/exports/{teams,projects}`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`teams.rs`](./teams.rs) | `export_teams_handler` | `GET /api/v1/admin/exports/teams` |
| [`projects.rs`](./projects.rs) | `export_projects_handler` | `GET /api/v1/admin/exports/projects` |
