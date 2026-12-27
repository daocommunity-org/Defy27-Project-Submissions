# Auth Repositories (`src/repositories/auth/`)

Lean, one-function-per-file SeaORM repository modules re-exported from [`mod.rs`](./mod.rs).

| Subfolder | Table(s) | Files / Functions |
| :--- | :--- | :--- |
| [`oauth_attempts/`](./oauth_attempts/README.md) | `oauth_login_attempts` | `insert.rs` (`insert_oauth_attempt`), `consume.rs` (`consume_oauth_attempt` with `FOR UPDATE` locking) |
| [`allowlist/`](./allowlist/README.md) | `admin_login_allowlist`, `allowlist` | `find_admin.rs`, `find_admin_no_lock.rs`, `find_event.rs`, `find_active_admin_by_user.rs`, `find_active_by_id.rs`, `find_active_by_user.rs`, `find_admin_singleton_for_update.rs`, `find_any_by_email.rs`, `find_by_id.rs`, `find_by_id_for_update.rs`, `bind_admin.rs`, `bind_user.rs`, `insert.rs`, `insert_admin.rs`, `update.rs`, `update_admin.rs`, `filter.rs`, `list.rs`, `lock_admin_boundary.rs` |
| [`users/`](./users/README.md) | `users` | `find_by_id.rs`, `find_by_id_for_update.rs`, `find_by_email.rs` (`lower(email) = lower($1)`), `insert.rs`, `update.rs` |
| [`identities/`](./identities/README.md) | `identities` | `find.rs` (`find_identity`), `insert.rs` (`insert_identity`) |
| [`sessions/`](./sessions/README.md) | `sessions` | `insert.rs`, `find_active_by_hash.rs`, `update_csrf.rs`, `revoke.rs`, `revoke_all_for_user.rs`, `revoke_by_allowlist.rs`, `revoke_all_admin.rs` |
