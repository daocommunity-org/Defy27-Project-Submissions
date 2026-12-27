# User Profile Handlers (`src/handlers/v1/users/`)

Thin HTTP handlers for `/api/v1/users`:

| File | Handler | Route |
| :--- | :--- | :--- |
| [`get_me.rs`](./get_me.rs) | `get_my_profile_handler` | `GET /api/v1/users/me` |
| [`update_me.rs`](./update_me.rs) | `update_my_profile_handler` | `PATCH /api/v1/users/me` |
| [`get_public.rs`](./get_public.rs) | `get_public_profile_handler` | `GET /api/v1/users/{user_id}` |
