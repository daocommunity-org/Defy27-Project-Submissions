# User Profile Services (`src/services/v1/users/`)

Business logic for `/api/v1/users`:

| File | Function | Description |
| :--- | :--- | :--- |
| [`resolve_sponsor.rs`](./resolve_sponsor.rs) | `resolve_sponsor_summary` | Loads `SponsorSummaryDto` when `role == SPONSOR`. |
| [`get_me.rs`](./get_me.rs) | `get_my_profile` | Returns the caller's full profile, live role, email, and optional sponsor org. |
| [`update_me.rs`](./update_me.rs) | `update_my_profile` | Atomically updates `displayName`, `avatarUrl`, `githubUrl`, and `linkedinUrl` under `FOR UPDATE` locking, re-verifies live role, and logs `USER_PROFILE_UPDATED`. |
| [`get_public.rs`](./get_public.rs) | `get_public_profile` | Public-safe profile lookup by UUID (omits `email`; returns `404` for disabled, revoked, or dual-role-corrupt users). |
