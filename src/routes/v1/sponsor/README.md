# Sponsor Portal Routes (`src/routes/v1/sponsor/`)

Axum route definitions for `/api/v1/sponsor/projects*`, guarded by `require_sponsor_middleware` and `Cache-Control: no-store`.

| File | Route |
| :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `GET /projects` |
| [`get_project.rs`](./get_project.rs) | `GET /projects/{project_id}` |
