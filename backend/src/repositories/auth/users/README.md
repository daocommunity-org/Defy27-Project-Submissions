# User Repositories (`src/repositories/auth/users/`)

One-function-per-file SeaORM queries and mutations for `users`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`find_by_id.rs`](./find_by_id.rs) | `pub async fn find_user_by_id<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<Option<users::Model>, DbErr>` | Looks up a user by UUID primary key |
| [`find_by_id_for_update.rs`](./find_by_id_for_update.rs) | `pub async fn find_user_by_id_for_update<C: ConnectionTrait>(db: &C, id: Uuid) -> Result<Option<users::Model>, DbErr>` | Locks (`FOR UPDATE`) and fetches a user by UUID |
| [`find_by_email.rs`](./find_by_email.rs) | `pub async fn find_user_by_email<C: ConnectionTrait>(db: &C, email: &str) -> Result<Option<users::Model>, DbErr>` | Looks up a user by case-insensitive email |
| [`insert.rs`](./insert.rs) | `pub async fn insert_user<C: ConnectionTrait>(db: &C, model: users::ActiveModel) -> Result<users::Model, DbErr>` | Inserts a new user account row |
| [`update.rs`](./update.rs) | `pub async fn update_user<C: ConnectionTrait>(db: &C, model: users::ActiveModel) -> Result<users::Model, DbErr>` | Updates an existing user account row |
