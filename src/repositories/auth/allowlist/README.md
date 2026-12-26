# Allowlist Repositories (`src/repositories/auth/allowlist/`)

One-function-per-file SeaORM queries and mutations for `admin_login_allowlist` and `allowlist`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`find_admin.rs`](./find_admin.rs) | `pub async fn find_active_admin_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<admin_login_allowlist::Model>, DbErr>` | Finds the active singleton admin allowlist entry by case-insensitive email |
| [`find_event.rs`](./find_event.rs) | `pub async fn find_active_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` entry by case-insensitive email |
| [`bind_admin.rs`](./bind_admin.rs) | `pub async fn bind_admin_user<C: ConnectionTrait>(db: &C, admin: admin_login_allowlist::Model, user_id: Uuid) -> Result<admin_login_allowlist::Model, DbErr>` | Sets `user_id` on the singleton admin allowlist row on first login |
| [`bind_user.rs`](./bind_user.rs) | `pub async fn bind_allowlist_user<C: ConnectionTrait>(db: &C, entry: allowlist::Model, user_id: Uuid) -> Result<allowlist::Model, DbErr>` | Sets `user_id` on an `allowlist` row on first login |
