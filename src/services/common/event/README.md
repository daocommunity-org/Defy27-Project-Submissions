# Common Event Guards (`src/services/common/event`)

Reusable fail-closed time-window guards shared by future team, submission, and showcase services.

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`assert_window_open.rs`](./assert_window_open.rs) | `assert_event_window_open` | Returns `403` unless `event_settings` exists and `start_at <= now < end_at` |
| [`assert_showcase_open.rs`](./assert_showcase_open.rs) | `assert_showcase_open` | Returns `403` unless `event_settings` exists and `now >= showcase_release_at` |
