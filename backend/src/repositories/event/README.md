# Event Settings Repository (`src/repositories/event`)

SeaORM queries and locks for the singleton `event_settings` table.

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`find_event_settings.rs`](./find_event_settings.rs) | `find_event_settings` | Fetches singleton `event_settings` row (`singleton = true`) |
| [`find_event_settings_for_update.rs`](./find_event_settings_for_update.rs) | `find_event_settings_for_update` | Fetches singleton row with `FOR UPDATE` row locking |
| [`lock_event_settings.rs`](./lock_event_settings.rs) | `lock_event_settings` | Acquires transaction-scoped advisory lock (`727_003`) to serialize concurrent initial upserts |
| [`insert_event_settings.rs`](./insert_event_settings.rs) | `insert_event_settings` | Inserts singleton `event_settings` row |
| [`update_event_settings.rs`](./update_event_settings.rs) | `update_event_settings` | Updates singleton `event_settings` row |
