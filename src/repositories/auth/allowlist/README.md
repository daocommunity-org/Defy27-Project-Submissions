# Allowlist Repositories (`src/repositories/auth/allowlist/`)

One-function-per-file SeaORM queries and mutations for `admin_login_allowlist` and `allowlist`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`find_admin.rs`](./find_admin.rs) | `pub async fn find_active_admin_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<admin_login_allowlist::Model>, DbErr>` | Finds the active singleton admin allowlist entry by case-insensitive email (`lower(email) = lower($1)`) under `FOR UPDATE` |
| [`find_admin_no_lock.rs`](./find_admin_no_lock.rs) | `find_active_admin_allowlist_unlocked` | Non-locking lookup of active singleton admin allowlist by email (prevents AB-BA deadlock under shared boundary lock) |
| [`find_event.rs`](./find_event.rs) | `pub async fn find_active_allowlist<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` entry by case-insensitive email (`lower(email) = lower($1)`) under `FOR UPDATE` |
| [`find_active_admin_by_user.rs`](./find_active_admin_by_user.rs) | `pub async fn find_active_admin_by_user_id<C: ConnectionTrait>(db: &C, user_id: Uuid) -> Result<Option<admin_login_allowlist::Model>, DbErr>` | Finds an active singleton admin allowlist row bound to `user_id` |
| [`find_active_by_id.rs`](./find_active_by_id.rs) | `pub async fn find_active_allowlist_by_id<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` row by primary key `id` |
| [`find_active_by_user.rs`](./find_active_by_user.rs) | `pub async fn find_active_allowlist_by_user_id<C: ConnectionTrait>(db: &C, user_id: Uuid) -> Result<Option<allowlist::Model>, DbErr>` | Finds an active `allowlist` row bound to `user_id` |
| [`find_active_by_user_id_for_update.rs`](./find_active_by_user_id_for_update.rs) | `find_active_allowlist_by_user_id_for_update` | Locks (`FOR UPDATE`) the active `allowlist` row bound to `user_id` |
| [`bind_admin.rs`](./bind_admin.rs) | `pub async fn bind_admin_user<C: ConnectionTrait>(db: &C, admin: admin_login_allowlist::Model, user_id: Uuid, now: DateTime<FixedOffset>) -> Result<(), DbErr>` | Atomically binds `user_id`, `updated_at`, and `updated_by` when `user_id IS NULL AND revoked_at IS NULL` |
| [`bind_user.rs`](./bind_user.rs) | `pub async fn bind_allowlist_user<C: ConnectionTrait>(db: &C, entry: allowlist::Model, user_id: Uuid, now: DateTime<FixedOffset>) -> Result<(), DbErr>` | Atomically binds `user_id`, `updated_at`, and `updated_by` when `user_id IS NULL AND revoked_at IS NULL` |
| [`filter.rs`](./filter.rs) | `AllowlistFilter` | Search, role-scope, status, registration, sponsor, and pagination filter struct |
| [`find_admin_singleton_for_update.rs`](./find_admin_singleton_for_update.rs) | `find_admin_singleton_for_update` | Locks singleton `admin_login_allowlist` row (`FOR UPDATE`) regardless of `revoked_at` |
| [`find_any_by_email.rs`](./find_any_by_email.rs) | `find_any_allowlist_by_email` | Case-insensitive lookup across active and revoked `allowlist` entries |
| [`find_by_id.rs`](./find_by_id.rs) | `find_allowlist_by_id` | Non-locking lookup of an `allowlist` row by UUID (used for early role checks to prevent deadlocks) |
| [`find_by_id_for_update.rs`](./find_by_id_for_update.rs) | `find_allowlist_by_id_for_update` | Locks `allowlist` row by UUID (`FOR UPDATE`) regardless of `revoked_at` |
| [`insert.rs`](./insert.rs) | `insert_allowlist` | Inserts a new `allowlist` entry |
| [`insert_admin.rs`](./insert_admin.rs) | `insert_admin_allowlist` | Inserts the singleton `admin_login_allowlist` row |
| [`list.rs`](./list.rs) | `list_allowlist` | Role-scoped, filtered, paginated `allowlist` query |
| [`lock_admin_boundary.rs`](./lock_admin_boundary.rs) | `lock_admin_allowlist_boundary` | Transaction-scoped advisory lock serializing `bootstrap_admin` (exclusive) against allowlist writes (shared) |
| [`update.rs`](./update.rs) | `update_allowlist` | Persists changes to an `allowlist` row |
| [`update_admin.rs`](./update_admin.rs) | `update_admin_allowlist` | Persists changes to the singleton `admin_login_allowlist` row |
