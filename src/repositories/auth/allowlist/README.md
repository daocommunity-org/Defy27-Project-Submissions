# Allowlist Repositories (`src/repositories/auth/allowlist/`)

One-function-per-file SeaORM queries and mutations for `admin_login_allowlist` and `allowlist`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`find_admin.rs`](./find_admin.rs) | `pub async fn find_active_admin_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<admin_login_allowlist::Model>, DbErr>` | Finds the active singleton admin allowlist entry by case-insensitive email (`lower(email) = lower($1)`) under `FOR UPDATE` |
| [`find_event.rs`](./find_event.rs) | `pub async fn find_active_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` entry by case-insensitive email (`lower(email) = lower($1)`) under `FOR UPDATE` |
| [`find_active_admin_by_user.rs`](./find_active_admin_by_user.rs) | `pub async fn find_active_admin_by_user_id<C: ConnectionTrait>(db: &C, user_id: Uuid) -> Result<Option<admin_login_allowlist::Model>, DbErr>` | Finds an active singleton admin allowlist row bound to `user_id` |
| [`find_active_by_id.rs`](./find_active_by_id.rs) | `pub async fn find_active_allowlist_by_id<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` row by primary key `id` |
| [`find_active_by_user.rs`](./find_active_by_user.rs) | `pub async fn find_active_allowlist_by_user_id<C: ConnectionTrait>(db: &C, user_id: Uuid) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` row bound to `user_id` |
| [`bind_admin.rs`](./bind_admin.rs) | `pub async fn bind_admin_user<C: ConnectionTrait>(db: &C, admin: admin_login_allowlist::Model, user_id: Uuid) -> Result<(), DbErr>` | Atomically binds `user_id` only when `user_id IS NULL AND revoked_at IS NULL` |
| [`bind_user.rs`](./bind_user.rs) | `pub async fn bind_allowlist_user<C: ConnectionTrait>(db: &C, entry: allowlist::Model, user_id: Uuid) -> Result<(), DbErr>` | Atomically binds `user_id` only when `user_id IS NULL AND revoked_at IS NULL` |
