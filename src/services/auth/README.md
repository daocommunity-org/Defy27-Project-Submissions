# Auth Services (`src/services/auth/`)

Lean, single-concern service modules re-exported from [`mod.rs`](./mod.rs).

| File | Signature / Types | Responsibility |
| :--- | :--- | :--- |
| [`google_start.rs`](./google_start.rs) | `start_google_login(state: &AppState) -> AppResult<GoogleStartResult>` | Uses `openidconnect` + cached `AppState::google_client()` to create `oauth_login_attempts` and build the Google OIDC authorization URL |
| [`google_callback.rs`](./google_callback.rs) | `complete_google_callback(state: &AppState, code: &str, oauth_state: &str, browser_binding: &str) -> GoogleCallbackOutcome` | Atomically consumes the attempt (`FOR UPDATE`), verifies the OIDC `id_token` via `openidconnect`, checks allowlists, binds user/identity, and issues a 24h session |
| [`csrf.rs`](./csrf.rs) | `rotate_csrf(db: &DatabaseConnection, session: sessions::Model) -> AppResult<String>` | Rotates `sessions.csrf_hash` |
| [`logout.rs`](./logout.rs) | `logout_session(db: &DatabaseConnection, session: sessions::Model) -> AppResult<()>` | Revokes the current session |
| [`logout_all.rs`](./logout_all.rs) | `logout_all_sessions(db: &DatabaseConnection, user_id: Uuid) -> AppResult<()>` | Revokes all active sessions for a user |
| [`reverify_actor.rs`](./reverify_actor.rs) | `reverify_actor_role<C: ConnectionTrait>(txn: &C, auth: &AuthContext, allowed: &[PlatformRole]) -> AppResult<PlatformRole>` | Re-verifies user, allowlist/admin row (`FOR UPDATE`), dual-role exclusivity, sponsor linkage, and role membership inside write transactions |
