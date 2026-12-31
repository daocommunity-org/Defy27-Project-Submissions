# Sponsor Portal Handlers (`src/handlers/v1/sponsor/`)

Thin HTTP handlers for `/api/v1/sponsor/projects*`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `list_sponsor_projects_handler` | `GET /api/v1/sponsor/projects` |
| [`get_project.rs`](./get_project.rs) | `get_sponsor_project_handler` | `GET /api/v1/sponsor/projects/{project_id}` |
| [`stats.rs`](./stats.rs) | `get_sponsor_stats_handler` | `GET /api/v1/sponsor/stats` |
| [`export_projects.rs`](./export_projects.rs) | `export_sponsor_projects_handler` | `GET /api/v1/sponsor/projects/export` |
