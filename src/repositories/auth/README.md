# Auth Repositories (`src/repositories/auth/`)

Lean, one-function-per-file SeaORM repository modules re-exported from [`mod.rs`](./mod.rs).

| Subfolder | Table(s) | Files / Functions |
| :--- | :--- | :--- |
| `oauth_attempts/` | `oauth_login_attempts` | `insert.rs` (`insert_oauth_attempt`), `consume.rs` (`consume_oauth_attempt`) |
| `allowlist/` | `admin_login_allowlist`, `allowlist` | `find_admin.rs`, `find_event.rs`, `bind_admin.rs`, `bind_user.rs` |
| `users/` | `users` | `find_by_id.rs`, `find_by_email.rs`, `insert.rs`, `update.rs` |
| `identities/` | `identities` | `find.rs` (`find_identity`), `insert.rs` (`insert_identity`) |
| `sessions/` | `sessions` | `insert.rs`, `find_active_by_hash.rs`, `update_csrf.rs`, `revoke.rs`, `revoke_all_for_user.rs` |
