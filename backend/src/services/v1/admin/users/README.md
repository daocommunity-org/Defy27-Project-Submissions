# Admin User Kill-Switch Services (`src/services/v1/admin/users/`)

Root `ADMIN`-only account disable/enable services with immediate session revocation and audit logging.

| File | Function | Description |
| :--- | :--- | :--- |
| [`disable.rs`](./disable.rs) | `disable_user` | Disables account (blocks self/root `ADMIN`), revokes all active sessions, logs `USER_DISABLED`. |
| [`enable.rs`](./enable.rs) | `enable_user` | Re-enables account without reviving old revoked sessions, logs `USER_ENABLED`. |
