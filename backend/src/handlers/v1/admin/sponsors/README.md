# Admin Sponsor Handlers (`src/handlers/v1/admin/sponsors/`)

| File | Handler | Method & Path | Status |
| :--- | :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_sponsors_handler` | `GET /api/v1/admin/sponsors` | `200 OK` |
| [`get.rs`](./get.rs) | `get_sponsor_handler` | `GET /api/v1/admin/sponsors/{sponsor_id}` | `200 OK` / `404` |
| [`create.rs`](./create.rs) | `create_sponsor_handler` | `POST /api/v1/admin/sponsors` | `201 Created` |
| [`update.rs`](./update.rs) | `update_sponsor_handler` | `PATCH /api/v1/admin/sponsors/{sponsor_id}` | `200 OK` |
