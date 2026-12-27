# Public Track Routes (`src/routes/v1/tracks/`)

Public read-only routes mounted at `/api/v1/tracks` with `Cache-Control: no-store`:

| File | Method & Path | Access | Handler |
| :--- | :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `GET /api/v1/tracks` | Public | `list_tracks_handler` |
| [`get.rs`](./get.rs) | `GET /api/v1/tracks/{track_id}` | Public | `get_track_handler` |
