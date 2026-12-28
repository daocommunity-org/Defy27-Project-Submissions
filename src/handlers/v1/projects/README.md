# Project Handlers (`src/handlers/v1/projects/`)

Thin `PARTICIPANT`-only HTTP handlers for `/api/v1/projects`:

| File | Handler | Route |
| :--- | :--- | :--- |
| [`create.rs`](./create.rs) | `create_project_handler` | `POST /api/v1/projects` |
| [`get_me.rs`](./get_me.rs) | `get_my_project_handler` | `GET /api/v1/projects/me` |
| [`update_me.rs`](./update_me.rs) | `update_my_project_handler` | `PATCH /api/v1/projects/me` |
| [`submit.rs`](./submit.rs) | `submit_my_project_handler` | `POST /api/v1/projects/me/submit` |
