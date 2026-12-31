# OAuth Attempts Repositories (`src/repositories/auth/oauth_attempts/`)

One-function-per-file SeaORM queries and mutations for `oauth_login_attempts`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`insert.rs`](./insert.rs) | `pub async fn insert_oauth_attempt<C: ConnectionTrait>(db: &C, model: oauth_login_attempts::ActiveModel) -> Result<oauth_login_attempts::Model, DbErr>` | Persists a new single-use OAuth login attempt |
| [`consume.rs`](./consume.rs) | `pub async fn consume_oauth_attempt<C: ConnectionTrait>(db: &C, state_hash: Vec<u8>, binding_hash: Vec<u8>, now: DateTime<FixedOffset>) -> Result<Option<oauth_login_attempts::Model>, DbErr>` | Selects an unconsumed, non-expired attempt with `FOR UPDATE` (`.lock_exclusive()`) and atomically sets `consumed_at` so concurrent callbacks cannot replay it |
