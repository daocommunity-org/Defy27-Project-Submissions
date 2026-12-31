# Admin Track Services (`src/services/v1/admin/tracks/`)

Root `ADMIN`-only business logic for `/api/v1/admin/tracks`:

| File | Function | Description |
| :--- | :--- | :--- |
| [`create_track.rs`](./create_track.rs) | `create_track` | Creates a `MAIN` or `SPONSOR` track, verifies sponsor org, logs `TRACK_CREATED`. |
| [`update_track.rs`](./update_track.rs) | `update_track` | Updates a track under `FOR UPDATE` locking, validates effective `(kind, sponsorId)`. |
| [`delete_track.rs`](./delete_track.rs) | `delete_track` | Deletes a track (cascades prizes) and logs `TRACK_DELETED`. |
| [`create_prize.rs`](./create_prize.rs) | `create_track_prize` | Adds a prize tier under a locked parent track, logs `TRACK_PRIZE_CREATED`. |
| [`update_prize.rs`](./update_prize.rs) | `update_track_prize` | Updates a prize scoped to `(track_id, prize_id)` and logs `TRACK_PRIZE_UPDATED`. |
| [`delete_prize.rs`](./delete_prize.rs) | `delete_track_prize` | Deletes a prize scoped to `(track_id, prize_id)` and logs `TRACK_PRIZE_DELETED`. |
