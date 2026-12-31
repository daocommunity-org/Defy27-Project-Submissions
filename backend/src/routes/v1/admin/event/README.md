# Admin Event Routes (`src/routes/v1/admin/event`)

| File | Route | Middleware |
| :--- | :--- | :--- |
| [`update.rs`](./update.rs) | `PATCH /api/v1/admin/event` | `require_admin_middleware`, `require_csrf_middleware`, `256 KiB` body limit, `Cache-Control: no-store` (inherited) |
