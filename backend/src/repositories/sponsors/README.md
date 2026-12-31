# Sponsors Repository (`src/repositories/sponsors/`)

Database queries and mutations for simplified sponsor organizations (`sponsors`).

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`filter.rs`](./filter.rs) | `SponsorFilter` | Search and pagination filter struct |
| [`find_by_id.rs`](./find_by_id.rs) | `find_sponsor_by_id` | Looks up a sponsor org by UUID |
| [`find_by_id_for_update.rs`](./find_by_id_for_update.rs) | `find_sponsor_by_id_for_update` | Locks and fetches a sponsor org (`FOR UPDATE`) |
| [`find_by_name.rs`](./find_by_name.rs) | `find_sponsor_by_name` | Case-insensitive trimmed name lookup |
| [`insert.rs`](./insert.rs) | `insert_sponsor` | Inserts a new sponsor org row |
| [`update.rs`](./update.rs) | `update_sponsor` | Updates an existing sponsor org row |
| [`list.rs`](./list.rs) | `list_sponsors` | Paginated search query using escaped `ILIKE` |
