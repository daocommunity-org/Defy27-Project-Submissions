# Admin Track Routes (`src/routes/v1/admin/tracks/`)

Root `ADMIN`-only, CSRF-protected routes mounted under `/api/v1/admin/tracks` (inherits `Cache-Control: no-store`):

| File | Method & Path | Body Limit |
| :--- | :--- | :--- |
| [`create_track.rs`](./create_track.rs) | `POST /api/v1/admin/tracks` | `64 KiB` |
| [`update_track.rs`](./update_track.rs) | `PATCH /api/v1/admin/tracks/{track_id}` | `64 KiB` |
| [`delete_track.rs`](./delete_track.rs) | `DELETE /api/v1/admin/tracks/{track_id}` | `4 KiB` |
| [`create_prize.rs`](./create_prize.rs) | `POST /api/v1/admin/tracks/{track_id}/prizes` | `64 KiB` |
| [`update_prize.rs`](./update_prize.rs) | `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `64 KiB` |
| [`delete_prize.rs`](./delete_prize.rs) | `DELETE /api/v1/admin/tracks/{track_id}/prizes/{prize_id}` | `4 KiB` |
