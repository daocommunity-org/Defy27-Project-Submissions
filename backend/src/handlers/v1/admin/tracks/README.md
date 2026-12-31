# Admin Track Handlers (`src/handlers/v1/admin/tracks/`)

Thin root `ADMIN`-only HTTP handlers for `/api/v1/admin/tracks`:

| File | Handler | Route |
| :--- | :--- | :--- |
| [`create_track.rs`](./create_track.rs) | `create_track_handler` | `POST /api/v1/admin/tracks` |
| [`update_track.rs`](./update_track.rs) | `update_track_handler` | `PATCH /api/v1/admin/tracks/{track_id}` |
| [`delete_track.rs`](./delete_track.rs) | `delete_track_handler` | `DELETE /api/v1/admin/tracks/{track_id}` |
| [`create_prize.rs`](./create_prize.rs) | `create_track_prize_handler` | `POST /api/v1/admin/tracks/{track_id}/prizes` |
| [`update_prize.rs`](./update_prize.rs) | `update_track_prize_handler` | `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}` |
| [`delete_prize.rs`](./delete_prize.rs) | `delete_track_prize_handler` | `DELETE /api/v1/admin/tracks/{track_id}/prizes/{prize_id}` |
