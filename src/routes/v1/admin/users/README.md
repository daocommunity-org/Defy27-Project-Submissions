# Admin User Kill-Switch Routes (`src/routes/v1/admin/users/`)

Root `ADMIN`-only CSRF-protected route definitions for `/api/v1/admin/users/{user_id}/{disable,enable}`.

| File | Route |
| :--- | :--- |
| [`disable.rs`](./disable.rs) | `POST /{user_id}/disable` |
| [`enable.rs`](./enable.rs) | `POST /{user_id}/enable` |
