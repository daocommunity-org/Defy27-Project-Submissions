# Admin & OC Project Handlers (`src/handlers/v1/admin/projects/`)

Thin HTTP handlers for `/api/v1/admin/projects*`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_admin_projects_handler` | `GET /api/v1/admin/projects` |
| [`get.rs`](./get.rs) | `get_admin_project_handler` | `GET /api/v1/admin/projects/{project_id}` |
| [`assign_award.rs`](./assign_award.rs) | `assign_project_award_handler` | `POST /api/v1/admin/projects/{project_id}/awards` |
| [`remove_award.rs`](./remove_award.rs) | `remove_project_award_handler` | `DELETE /api/v1/admin/projects/{project_id}/awards/{prize_id}` |
| [`disqualify.rs`](./disqualify.rs) | `disqualify_project_handler` | `POST /api/v1/admin/projects/{project_id}/disqualify` |
| [`reinstate.rs`](./reinstate.rs) | `reinstate_project_handler` | `POST /api/v1/admin/projects/{project_id}/reinstate` |
