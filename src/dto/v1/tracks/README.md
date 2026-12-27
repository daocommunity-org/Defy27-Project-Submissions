# Track DTOs (`src/dto/v1/tracks/`)

Public track and prize DTOs for `/api/v1/tracks`:

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`track_sponsor_dto.rs`](./track_sponsor_dto.rs) | `TrackSponsorDto` | Embedded sponsor summary (`id`, `name`, `logoUrl`, `websiteUrl`). |
| [`track_prize_dto.rs`](./track_prize_dto.rs) | `TrackPrizeDto` | Nested prize entry (`id`, `trackId`, `prizeName`, `prize`, `description`, `displayOrder`). |
| [`track_dto.rs`](./track_dto.rs) | `TrackDto` | Full public track representation with nested `prizes[]` and optional `sponsor`. |
| [`list_tracks_query.rs`](./list_tracks_query.rs) | `ListTracksQuery` | Paginated query (`page`, `limit`, `kind`, `sponsorId`, `q`). |
| [`list_tracks_response.rs`](./list_tracks_response.rs) | `ListTracksResponse` | Paginated track listing response envelope. |
