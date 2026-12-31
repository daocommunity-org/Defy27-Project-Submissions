# Admin Access Routes (`src/routes/v1/admin/access/`)

| File | Method & Path | Middleware |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `GET /api/v1/admin/access` | `require_oc_or_admin_middleware` |
| [`create.rs`](./create.rs) | `POST /api/v1/admin/access` | `require_oc_or_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
| [`import.rs`](./import.rs) | `POST /api/v1/admin/access/import` | `require_oc_or_admin_middleware` + `require_csrf_middleware` + `512 KiB` body limit |
| [`update_email.rs`](./update_email.rs) | `PATCH /api/v1/admin/access/{access_id}/email` | `require_oc_or_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
| [`revoke.rs`](./revoke.rs) | `POST /api/v1/admin/access/{access_id}/revoke` | `require_oc_or_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
| [`restore.rs`](./restore.rs) | `POST /api/v1/admin/access/{access_id}/restore` | `require_oc_or_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
| [`update_role.rs`](./update_role.rs) | `PATCH /api/v1/admin/access/{access_id}` | `require_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
