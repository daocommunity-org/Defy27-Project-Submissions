# Admin Sponsor Services (`src/services/admin/sponsors/`)

One-function-per-file sponsor organization services.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`list.rs`](./list.rs) | `list_sponsors` | Paginated search listing (`OC` and `ADMIN`) |
| [`get.rs`](./get.rs) | `get_sponsor` | Fetch single sponsor org by UUID (`404` if missing) |
| [`create.rs`](./create.rs) | `create_sponsor` | Root `ADMIN`-only create with transactional role re-verification, URL/length validation, `23505` -> `409`, and `SPONSOR_CREATED` audit log |
| [`update.rs`](./update.rs) | `update_sponsor` | Root `ADMIN`-only partial update (`FOR UPDATE` lock, nullable URL/description clearing, `updated_at`/`updated_by`, `SPONSOR_UPDATED` audit log) |
