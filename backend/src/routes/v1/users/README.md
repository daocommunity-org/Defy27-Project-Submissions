# User Profile Routes (`src/routes/v1/users/`)

Route definitions mounted at `/api/v1/users` with `Cache-Control: no-store`:

| File | Method & Path | Access | Limits / Middleware |
| :--- | :--- | :--- | :--- |
| [`get_me.rs`](./get_me.rs) | `GET /api/v1/users/me` | Authenticated (any role) | `AuthContext` |
| [`update_me.rs`](./update_me.rs) | `PATCH /api/v1/users/me` | Authenticated (any role) | `AuthContext` + CSRF + `64 KiB` limit |
| [`get_public.rs`](./get_public.rs) | `GET /api/v1/users/{user_id}` | Public | None (omits private `email`) |
