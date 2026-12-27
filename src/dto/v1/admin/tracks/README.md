# Admin Track DTOs (`src/dto/v1/admin/tracks/`)

Request DTOs for `/api/v1/admin/tracks` (root `ADMIN` only):

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`create_track_request.rs`](./create_track_request.rs) | `CreateTrackRequest` | Creates a `MAIN` or `SPONSOR` track. |
| [`update_track_request.rs`](./update_track_request.rs) | `UpdateTrackRequest` | Partially updates a track (distinguishes omitted vs `null` for `sponsorId` and `description`). |
| [`create_track_prize_request.rs`](./create_track_prize_request.rs) | `CreateTrackPrizeRequest` | Adds a prize tier (`prizeName`, string `prize`) under a track. |
| [`update_track_prize_request.rs`](./update_track_prize_request.rs) | `UpdateTrackPrizeRequest` | Partially updates a prize tier. |
