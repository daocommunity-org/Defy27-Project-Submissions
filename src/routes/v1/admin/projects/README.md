# Admin & OC Project Routes (`src/routes/v1/admin/projects/`)

Axum route definitions for `/api/v1/admin/projects*` (`OC`/`ADMIN` reads, root `ADMIN` + CSRF writes with tight body limits).

| File | Route |
| :--- | :--- |
| [`list.rs`](./list.rs) | `GET /` |
| [`get.rs`](./get.rs) | `GET /{project_id}` |
| [`assign_award.rs`](./assign_award.rs) | `POST /{project_id}/awards` |
| [`remove_award.rs`](./remove_award.rs) | `DELETE /{project_id}/awards/{prize_id}` |
| [`disqualify.rs`](./disqualify.rs) | `POST /{project_id}/disqualify` |
| [`reinstate.rs`](./reinstate.rs) | `POST /{project_id}/reinstate` |
