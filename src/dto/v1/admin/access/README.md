# Admin Access DTOs (`src/dto/v1/admin/access/`)

One-item-per-file DTOs for `/api/v1/admin/access`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`access_entry_dto.rs`](./access_entry_dto.rs) | `AccessEntryDto` | Allowlist entry response including `sponsorId` and audit columns |
| [`access_status_filter.rs`](./access_status_filter.rs) | `AccessStatusFilter` | `ACTIVE` / `REVOKED` query enum |
| [`list_access_query.rs`](./list_access_query.rs) | `ListAccessQuery` | `q`, `role`, `status`, `registered`, `sponsorId`, `page`, `limit` |
| [`list_access_response.rs`](./list_access_response.rs) | `ListAccessResponse` | `{ items, pagination }` |
| [`create_access_request.rs`](./create_access_request.rs) | `CreateAccessRequest` | `{ email, role, sponsorId? }` |
| [`import_access_request.rs`](./import_access_request.rs) | `ImportAccessRequest` | `{ emails, dryRun? }` (1..=1000 rows) |
| [`import_outcome.rs`](./import_outcome.rs) | `ImportOutcome` | Per-row outcome enum |
| [`import_row_result.rs`](./import_row_result.rs) | `ImportRowResult` | `{ email, outcome }` |
| [`import_counts.rs`](./import_counts.rs) | `ImportCounts` | Aggregate import counters |
| [`import_access_response.rs`](./import_access_response.rs) | `ImportAccessResponse` | `{ dryRun, counts, results }` |
| [`update_access_email_request.rs`](./update_access_email_request.rs) | `UpdateAccessEmailRequest` | `{ email, reason }` |
| [`update_access_role_request.rs`](./update_access_role_request.rs) | `UpdateAccessRoleRequest` | `{ role, sponsorId?, reason }` |
| [`reason_request.rs`](./reason_request.rs) | `ReasonRequest` | `{ reason }` |
