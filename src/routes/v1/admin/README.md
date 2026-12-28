# Admin Routes (`src/routes/v1/admin/`)

Composes `/api/v1/admin/*` routes with `Cache-Control: no-store`.

- [`event/`](./event/README.md) — Root `ADMIN`-only CSRF-protected `PATCH /api/v1/admin/event`.
- [`projects/`](./projects/README.md) — `OC`/`ADMIN` full project visibility, root `ADMIN`-only awards and disqualify/reinstate.
- [`teams/`](./teams/README.md) — `OC`/`ADMIN` full paginated team visibility (incl. join codes & member profiles).
- [`tracks/`](./tracks/README.md) — Root `ADMIN`-only CSRF-protected track and prize management.
- [`sponsors/`](./sponsors/README.md) — `OC`/`ADMIN` reads, root `ADMIN`-only CSRF-protected writes.
- [`access/`](./access/README.md) — `OC`/`ADMIN` list/add/import/email-edit/revoke/restore, root `ADMIN`-only role changes.
