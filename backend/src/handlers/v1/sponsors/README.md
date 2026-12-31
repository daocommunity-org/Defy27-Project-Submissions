# Public Sponsor Directory Handlers (`src/handlers/v1/sponsors/`)

Thin HTTP handlers for `/api/v1/sponsors*`.

| File | Handler | Route |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_public_sponsors_handler` | `GET /api/v1/sponsors` |
| [`get.rs`](./get.rs) | `get_public_sponsor_handler` | `GET /api/v1/sponsors/{sponsor_id}` |
