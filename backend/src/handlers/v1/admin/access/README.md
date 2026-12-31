# Admin Access Handlers (`src/handlers/v1/admin/access/`)

| File | Handler | Method & Path | Status |
| :--- | :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_access_handler` | `GET /api/v1/admin/access` | `200 OK` |
| [`create.rs`](./create.rs) | `create_access_handler` | `POST /api/v1/admin/access` | `201 Created` |
| [`import.rs`](./import.rs) | `import_access_handler` | `POST /api/v1/admin/access/import` | `200 OK` |
| [`update_email.rs`](./update_email.rs) | `update_access_email_handler` | `PATCH /api/v1/admin/access/{access_id}/email` | `200 OK` |
| [`update_role.rs`](./update_role.rs) | `update_access_role_handler` | `PATCH /api/v1/admin/access/{access_id}` | `200 OK` |
| [`revoke.rs`](./revoke.rs) | `revoke_access_handler` | `POST /api/v1/admin/access/{access_id}/revoke` | `200 OK` |
| [`restore.rs`](./restore.rs) | `restore_access_handler` | `POST /api/v1/admin/access/{access_id}/restore` | `200 OK` |
