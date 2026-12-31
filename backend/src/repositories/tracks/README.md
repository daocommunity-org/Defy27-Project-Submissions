# Track & Prize Repositories (`src/repositories/tracks/`)

One-item/one-function-per-file SeaORM queries and mutations for `tracks` and `track_prizes`, re-exported from [`mod.rs`](./mod.rs).

| File | Export | Description |
| :--- | :--- | :--- |
| [`filter.rs`](./filter.rs) | `TrackListFilter` | Filter & pagination options (`kind`, `sponsor_id`, `q`, `page`, `limit`). |
| [`find_track_by_id.rs`](./find_track_by_id.rs) | `find_track_by_id` | Looks up a track by UUID. |
| [`find_track_by_id_for_update.rs`](./find_track_by_id_for_update.rs) | `find_track_by_id_for_update` | Locks (`FOR UPDATE`) and fetches a track by UUID. |
| [`find_track_by_name.rs`](./find_track_by_name.rs) | `find_track_by_name` | Case-insensitive trimmed track name lookup. |
| [`insert_track.rs`](./insert_track.rs) | `insert_track` | Inserts a new track row. |
| [`update_track.rs`](./update_track.rs) | `update_track` | Updates an existing track row. |
| [`delete_track.rs`](./delete_track.rs) | `delete_track` | Deletes a track row (cascades prizes). |
| [`list_tracks.rs`](./list_tracks.rs) | `list_tracks` | Paginated listing with escaped `ILIKE` search across track, sponsor, and prize text. |
| [`list_prizes_by_track_ids.rs`](./list_prizes_by_track_ids.rs) | `list_prizes_by_track_ids` | Batch loads prizes ordered by `(display_order, created_at, id)`. |
| [`list_sponsors_by_ids.rs`](./list_sponsors_by_ids.rs) | `list_sponsors_by_ids` | Batch loads referenced sponsor organizations. |
| [`find_prize_by_id_and_track_for_update.rs`](./find_prize_by_id_and_track_for_update.rs) | `find_prize_by_id_and_track_for_update` | Locks (`FOR UPDATE`) a prize scoped to `(track_id, prize_id)`. |
| [`find_prize_by_id_for_update.rs`](./find_prize_by_id_for_update.rs) | `find_prize_by_id_for_update` | Locks (`FOR UPDATE`) a prize by UUID. |
| [`find_prize_by_track_and_name.rs`](./find_prize_by_track_and_name.rs) | `find_prize_by_track_and_name` | Case-insensitive trimmed prize name lookup within a track. |
| [`list_prizes_by_ids.rs`](./list_prizes_by_ids.rs) | `list_prizes_by_ids` | Batch loads track prizes by UUIDs. |
| [`list_tracks_by_ids.rs`](./list_tracks_by_ids.rs) | `list_tracks_by_ids` | Batch loads tracks by UUIDs. |
| [`list_tracks_by_sponsor_id.rs`](./list_tracks_by_sponsor_id.rs) | `list_tracks_by_sponsor_id` | Lists `SPONSOR` tracks owned by a sponsor org. |
| [`insert_prize.rs`](./insert_prize.rs) | `insert_prize` | Inserts a new track prize row. |
| [`update_prize.rs`](./update_prize.rs) | `update_prize` | Updates an existing track prize row. |
| [`delete_prize.rs`](./delete_prize.rs) | `delete_prize` | Deletes a prize scoped to `(track_id, prize_id)`. |
| [`count_prizes_by_track.rs`](./count_prizes_by_track.rs) | `count_prizes_by_track` | Counts prizes attached to a track. |
| [`lock_track_project_boundary.rs`](./lock_track_project_boundary.rs) | `lock_track_project_boundary` | Acquires the transaction-scoped PostgreSQL advisory lock (`727_005`) serializing `delete_track` against project writes touching tracks. |
