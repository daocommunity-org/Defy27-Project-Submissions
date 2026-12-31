# Project Routes (`src/routes/v1/projects/`)

`PARTICIPANT`-only routes mounted at `/api/v1/projects` with `Cache-Control: no-store`:

| File | Method & Path | Middleware / Body Limit |
| :--- | :--- | :--- |
| [`create.rs`](./create.rs) | `POST /api/v1/projects` | `PARTICIPANT` + CSRF + `256 KiB` limit |
| [`get_me.rs`](./get_me.rs) | `GET /api/v1/projects/me` | `PARTICIPANT` |
| [`update_me.rs`](./update_me.rs) | `PATCH /api/v1/projects/me` | `PARTICIPANT` + CSRF + `256 KiB` limit |
| [`submit.rs`](./submit.rs) | `POST /api/v1/projects/me/submit` | `PARTICIPANT` + CSRF + `64 KiB` limit |
