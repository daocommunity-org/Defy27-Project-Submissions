# Admin Sponsor Routes (`src/routes/v1/admin/sponsors/`)

| File | Method & Path | Middleware |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `GET /api/v1/admin/sponsors` | `require_oc_or_admin_middleware` |
| [`get.rs`](./get.rs) | `GET /api/v1/admin/sponsors/{sponsor_id}` | `require_oc_or_admin_middleware` |
| [`create.rs`](./create.rs) | `POST /api/v1/admin/sponsors` | `require_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
| [`update.rs`](./update.rs) | `PATCH /api/v1/admin/sponsors/{sponsor_id}` | `require_admin_middleware` + `require_csrf_middleware` + `64 KiB` body limit |
