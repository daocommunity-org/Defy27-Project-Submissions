# Event DTOs (`src/dto/v1/event`)

Public response DTOs for `GET /api/v1/event`.

| File | Item | Purpose |
| :--- | :--- | :--- |
| [`event_phase.rs`](./event_phase.rs) | `EventPhase` | `UPCOMING`, `ACTIVE`, `ENDED` phase enum derived from `[start_at, end_at)` |
| [`event_settings_dto.rs`](./event_settings_dto.rs) | `EventSettingsDto` | Public event settings plus server-computed `serverNow`, `phase`, `submissionsOpen`, and `showcaseOpen` (omits actor UUIDs) |
