# Public Showcase Handlers (`src/handlers/v1/showcase/`)

Thin HTTP handlers for `/api/v1/showcase/projects*`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `list_showcase_projects_handler` | `GET /api/v1/showcase/projects` |
| [`get_project.rs`](./get_project.rs) | `get_showcase_project_handler` | `GET /api/v1/showcase/projects/{slug}` |
