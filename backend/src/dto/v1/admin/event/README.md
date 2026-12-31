# Admin Event DTOs (`src/dto/v1/admin/event`)

Request and response DTOs for `PATCH /api/v1/admin/event`.

| File | Item | Purpose |
| :--- | :--- | :--- |
| [`admin_event_settings_dto.rs`](./admin_event_settings_dto.rs) | `AdminEventSettingsDto` | Flattens [`EventSettingsDto`](../../event/event_settings_dto.rs) plus `createdAt`, `createdBy`, `updatedBy` |
| [`update_event_settings_request.rs`](./update_event_settings_request.rs) | `UpdateEventSettingsRequest` | Strict partial update / initial upsert request payload (`deny_unknown_fields`, `Validate`) |
