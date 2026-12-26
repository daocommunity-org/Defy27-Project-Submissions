# Admin Event Services (`src/services/v1/admin/event`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`update.rs`](./update.rs) | `update_event_settings` | Advisory-locked singleton upsert/partial update (`ADMIN` only), enforces invariants, writes audit logs |
