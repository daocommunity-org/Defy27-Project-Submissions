# Public Track Services (`src/services/v1/tracks/`)

Read-only business logic for `/api/v1/tracks`:

| File | Function | Description |
| :--- | :--- | :--- |
| [`build_dto.rs`](./build_dto.rs) | `build_track_dto` | Assembles `TrackDto` from track, optional sponsor, and ordered prize models. |
| [`list.rs`](./list.rs) | `list_tracks` | Paginated listing with `q` NUL rejection and zero-N+1 batch loading. |
| [`get.rs`](./get.rs) | `get_track` | Single-track lookup with nested sponsor and ordered prizes (`404` if missing). |
