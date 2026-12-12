# Auth Services (`src/services/auth/`)

Lean, single-concern service modules re-exported from [`mod.rs`](./mod.rs).

| File | Core Function / Types | Responsibility |
| :--- | :--- | :--- |
| [`google_start.rs`](./google_start.rs) | `start_google_login`, `GoogleStartResult` | Creates `oauth_login_attempts` row and builds Google OAuth URL |
| [`google_callback.rs`](./google_callback.rs) | `complete_google_callback`, `GoogleCallbackOutcome` | Verifies OIDC token, checks allowlist, binds user/identity, issues session |
| [`csrf.rs`](./csrf.rs) | `rotate_csrf` | Rotates `sessions.csrf_hash` |
| [`logout.rs`](./logout.rs) | `logout_session` | Revokes the current session |
| [`logout_all.rs`](./logout_all.rs) | `logout_all_sessions` | Revokes all active sessions for a user |
