# Admin Sponsor DTOs (`src/dto/v1/admin/sponsors/`)

One-item-per-file DTOs for `/api/v1/admin/sponsors`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`sponsor_dto.rs`](./sponsor_dto.rs) | `SponsorDto` | Sponsor org response including `createdAt`, `createdBy`, `updatedAt`, `updatedBy` |
| [`list_sponsors_query.rs`](./list_sponsors_query.rs) | `ListSponsorsQuery` | `q`, `page` (default `1`), `limit` (default `25`) |
| [`list_sponsors_response.rs`](./list_sponsors_response.rs) | `ListSponsorsResponse` | `{ items, pagination }` |
| [`create_sponsor_request.rs`](./create_sponsor_request.rs) | `CreateSponsorRequest` | `{ name, logoUrl?, description?, websiteUrl? }` |
| [`update_sponsor_request.rs`](./update_sponsor_request.rs) | `UpdateSponsorRequest` | Partial update supporting explicit `null` clearing |
