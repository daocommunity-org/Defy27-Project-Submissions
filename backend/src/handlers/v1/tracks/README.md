# Public Track Handlers (`src/handlers/v1/tracks/`)

Thin HTTP handlers for `/api/v1/tracks`:

| File | Handler | Route |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_tracks_handler` | `GET /api/v1/tracks` |
| [`get.rs`](./get.rs) | `get_track_handler` | `GET /api/v1/tracks/{track_id}` |
