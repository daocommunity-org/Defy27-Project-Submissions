# Identity Repositories (`src/repositories/auth/identities/`)

One-function-per-file SeaORM queries and mutations for `identities`, re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`find.rs`](./find.rs) | `pub async fn find_identity<C: ConnectionTrait>(db: &C, issuer: &str, subject: &str) -> Result<Option<identities::Model>, DbErr>` | Looks up an OIDC identity by composite key `(issuer, subject)` |
| [`insert.rs`](./insert.rs) | `pub async fn insert_identity<C: ConnectionTrait>(db: &C, model: identities::ActiveModel) -> Result<identities::Model, DbErr>` | Inserts a new `(issuer, subject) -> user_id` binding |
