# Admin User Kill-Switch Handlers (`src/handlers/v1/admin/users/`)

Thin HTTP handlers for `/api/v1/admin/users/{user_id}/{disable,enable}`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`disable.rs`](./disable.rs) | `disable_user_handler` | `POST /api/v1/admin/users/{user_id}/disable` |
| [`enable.rs`](./enable.rs) | `enable_user_handler` | `POST /api/v1/admin/users/{user_id}/enable` |
