# Admin Event Services (`src/services/v1/admin/event`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`update.rs`](./update.rs) | `update_event_settings` | Advisory-locked singleton upsert/partial update (`ADMIN` only), rejects NUL bytes, writes audit logs |
| [`validate_invariants.rs`](./validate_invariants.rs) | `validate_event_invariants`, `MAX_TEAM_SIZE_CAP` | Validates `start_at < end_at <= showcase_release_at` and `1 <= min_team_size <= max_team_size <= 20` |
