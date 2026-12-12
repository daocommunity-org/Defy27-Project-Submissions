# API v1 Auth Routes (`src/routes/v1/auth/`)

Auth route definitions mounted under `/api/v1/auth` via `src/routes/v1/mod.rs`.

| File | Method & Path | Full URL | Handler Called |
| :--- | :--- | :--- | :--- |
| [`google_start.rs`](./google_start.rs) | `GET /google/start` | `GET /api/v1/auth/google/start` | `crate::handlers::v1::auth::google_start::google_start_handler` |
| [`google_callback.rs`](./google_callback.rs) | `GET /google/callback` | `GET /api/v1/auth/google/callback` | `crate::handlers::v1::auth::google_callback::google_callback_handler` |
| [`me.rs`](./me.rs) | `GET /me` | `GET /api/v1/auth/me` | `crate::handlers::v1::auth::me::me_handler` |
| [`csrf.rs`](./csrf.rs) | `GET /csrf` | `GET /api/v1/auth/csrf` | `crate::handlers::v1::auth::csrf::csrf_handler` |
| [`logout.rs`](./logout.rs) | `POST /logout` | `POST /api/v1/auth/logout` | `crate::handlers::v1::auth::logout::logout_handler` |
| [`logout_all.rs`](./logout_all.rs) | `POST /logout-all` | `POST /api/v1/auth/logout-all` | `crate::handlers::v1::auth::logout_all::logout_all_handler` |
