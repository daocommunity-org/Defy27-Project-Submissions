# Serde Utilities (`src/utils/serde/`)

Reusable Serde deserialization helpers shared across DTOs.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`nullable_string.rs`](./nullable_string.rs) | `deserialize_nullable_option` | Distinguishes omitted (`None`), explicit `null` (`Some(None)`), and string value (`Some(Some(...))`) on `PATCH` payloads |
| [`nullable_uuid.rs`](./nullable_uuid.rs) | `deserialize_nullable_uuid` | Distinguishes omitted (`None`), explicit `null` (`Some(None)`), and UUID value (`Some(Some(...))`) on `PATCH` payloads |
