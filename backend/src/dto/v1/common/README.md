# Common v1 DTOs (`src/dto/v1/common/`)

DTOs shared across multiple API v1 resources.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`pagination.rs`](./pagination.rs) | `PaginationDto` | Standard offset pagination metadata (`page`, `limit`, `totalItems`, `totalPages`, `hasNext`, `hasPrevious`) |
| [`reason_request.rs`](./reason_request.rs) | `ReasonRequest` | Mandatory audited operator `{ reason }` payload |
