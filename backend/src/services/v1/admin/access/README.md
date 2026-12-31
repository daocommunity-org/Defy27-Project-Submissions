# Admin Access Services (`src/services/v1/admin/access/`)

One-function-per-file allowlist and role management services enforcing `RolePolicy`, `reverify_actor_role`, sponsor org existence, dual-role exclusivity (via shared `727_002` advisory lock + non-locking `find_active_admin_allowlist_unlocked`), savepoint-isolated bulk import, immediate session revocation, and `audit_logs`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`list.rs`](./list.rs) | `list_access` | Role-scoped paginated list (`OC` never sees `OC` rows) |
| [`create.rs`](./create.rs) | `create_access` | Single entry add with sponsor org existence (`404`), admin/allowlist conflict (`409`), and `ALLOWLIST_CREATED` audit log |
| [`import.rs`](./import.rs) | `import_access` | Bulk `PARTICIPANT` import (1..=1000 rows, `dryRun`, savepoint-isolated `23505` recovery, summary audit log) |
| [`update_email.rs`](./update_email.rs) | `update_access_email` | Typo fix on unbound (`user_id IS NULL`) active entries (`409` if bound/revoked/colliding) |
| [`update_role.rs`](./update_role.rs) | `update_access_role` | Root `ADMIN`-only role/sponsor update with immediate session revocation |
| [`revoke.rs`](./revoke.rs) | `revoke_access` | Soft-revoke (`revoked_at = now()`) with early role preview (deadlock-free) and immediate session revocation |
| [`restore.rs`](./restore.rs) | `restore_access` | Clears `revoked_at` after dual-role check (old sessions remain dead) |
