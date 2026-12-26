# Admin Services (`src/services/admin/`)

Business logic for offline root admin bootstrap, sponsor organizations, and allowlist management.

## Contents

- [`mod.rs`](./mod.rs) — Lean re-exports.
- [`bootstrap_admin.rs`](./bootstrap_admin.rs) — `bootstrap_admin`, `BootstrapAdminOptions`, `BootstrapAdminOutcome` (idempotent initial seed and audited rotation revoking active admin sessions).
- [`validate_pagination.rs`](./validate_pagination.rs) — Enforces `page >= 1` and `1 <= limit <= 100`.
- [`sponsors/`](./sponsors/README.md) — `list_sponsors`, `get_sponsor`, `create_sponsor`, `update_sponsor` (root `ADMIN` writes, `OC`/`ADMIN` reads, audit columns + `audit_logs`).
- [`access/`](./access/README.md) — `list_access`, `create_access`, `import_access`, `update_access_email`, `update_access_role`, `revoke_access`, `restore_access`, `validate_role_and_sponsor`.
