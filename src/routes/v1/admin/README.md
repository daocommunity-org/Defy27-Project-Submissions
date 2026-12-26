# Admin Routes (`src/routes/v1/admin/`)

Composes `/api/v1/admin/*` routes with `Cache-Control: no-store`.

- [`sponsors/`](./sponsors/README.md) — `OC`/`ADMIN` reads, root `ADMIN`-only CSRF-protected writes.
- [`access/`](./access/README.md) — `OC`/`ADMIN` list/add/import/email-edit/revoke/restore, root `ADMIN`-only role changes.
