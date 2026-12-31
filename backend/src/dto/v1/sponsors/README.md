# Public Sponsor Directory DTOs (`src/dto/v1/sponsors/`)

Query and public-safe response DTOs for `/api/v1/sponsors*` (omits audit actor IDs and timestamps).

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`list_public_sponsors_query.rs`](./list_public_sponsors_query.rs) | `ListPublicSponsorsQuery` | Paginated search query (`q`, `page`, `limit`). |
| [`public_sponsor_dto.rs`](./public_sponsor_dto.rs) | `PublicSponsorDto` | Public sponsor organization card. |
| [`public_sponsor_track_dto.rs`](./public_sponsor_track_dto.rs) | `PublicSponsorTrackDto` | Sponsor track with nested ordered prizes. |
| [`public_sponsor_detail_dto.rs`](./public_sponsor_detail_dto.rs) | `PublicSponsorDetailDto` | Sponsor org detail plus its `SPONSOR` tracks. |
| [`list_public_sponsors_response.rs`](./list_public_sponsors_response.rs) | `ListPublicSponsorsResponse` | Paginated response wrapper. |
