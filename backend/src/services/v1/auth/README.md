# v1 Auth Services (`src/services/v1/auth/`)

One-item-per-file Google OAuth and session services for API v1.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`google_start_result.rs`](./google_start_result.rs) | `GoogleStartResult` | OAuth redirect URL and browser-binding secret |
| [`google_start.rs`](./google_start.rs) | `start_google_login` | Creates `oauth_login_attempts` row and builds Google OIDC URL |
| [`google_callback_outcome.rs`](./google_callback_outcome.rs) | `GoogleCallbackOutcome` | `Authorized` / `Denied` callback result enum |
| [`google_callback.rs`](./google_callback.rs) | `complete_google_callback` | Consumes attempt, verifies ID token, enforces allowlists, binds identity, issues session |
| [`csrf.rs`](./csrf.rs) | `rotate_csrf` | Rotates session `csrf_hash` |
| [`logout.rs`](./logout.rs) | `logout_session` | Revokes the current session |
| [`logout_all.rs`](./logout_all.rs) | `logout_all_sessions` | Revokes all active sessions for a user |
