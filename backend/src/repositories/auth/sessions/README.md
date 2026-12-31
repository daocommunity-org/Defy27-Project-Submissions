# Session Repositories (`src/repositories/auth/sessions/`)

One-function-per-file SeaORM queries and mutations for `sessions`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`insert.rs`](./insert.rs) | `pub async fn insert_session<C: ConnectionTrait>(db: &C, model: sessions::ActiveModel) -> Result<sessions::Model, DbErr>` | Inserts a new opaque session record |
| [`find_active_by_hash.rs`](./find_active_by_hash.rs) | `pub async fn find_active_session_by_hash<C: ConnectionTrait>(db: &C, token_hash: Vec<u8>, now: DateTime<FixedOffset>) -> Result<Option<sessions::Model>, DbErr>` | Finds an active (`revoked_at IS NULL AND expires_at > now`) session by SHA-256 `token_hash` |
| [`update_csrf.rs`](./update_csrf.rs) | `pub async fn update_session_csrf<C: ConnectionTrait>(db: &C, session: sessions::Model, csrf_hash: Vec<u8>) -> Result<sessions::Model, DbErr>` | Rotates `csrf_hash` for an active session |
| [`revoke.rs`](./revoke.rs) | `pub async fn revoke_session<C: ConnectionTrait>(db: &C, session: sessions::Model, now: DateTime<FixedOffset>) -> Result<sessions::Model, DbErr>` | Sets `revoked_at = now` for a single session |
| [`revoke_all_for_user.rs`](./revoke_all_for_user.rs) | `pub async fn revoke_all_user_sessions<C: ConnectionTrait>(db: &C, user_id: Uuid, now: DateTime<FixedOffset>) -> Result<(), DbErr>` | Sets `revoked_at = now` on all active sessions belonging to `user_id` |
| [`revoke_by_allowlist.rs`](./revoke_by_allowlist.rs) | `pub async fn revoke_sessions_by_allowlist_id<C: ConnectionTrait>(db: &C, allowlist_id: Uuid, now: DateTime<FixedOffset>) -> Result<u64, DbErr>` | Revokes all active sessions bound to `allowlist_id` |
| [`revoke_all_admin.rs`](./revoke_all_admin.rs) | `pub async fn revoke_all_admin_sessions<C: ConnectionTrait>(db: &C, now: DateTime<FixedOffset>) -> Result<u64, DbErr>` | Revokes all active root `ADMIN` sessions |
