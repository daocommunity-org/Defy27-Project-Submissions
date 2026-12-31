# API v1 Auth DTOs (`src/dto/v1/auth/`)

One-struct-per-file request and response DTOs re-exported from [`mod.rs`](./mod.rs).

| File | Struct | Derives / Serde | Used By |
| :--- | :--- | :--- | :--- |
| [`google_callback_query.rs`](./google_callback_query.rs) | `GoogleCallbackQuery` | `Debug`, `Deserialize` (`code`, `state`, `error`) | `GET /api/v1/auth/google/callback` |
| [`user_dto.rs`](./user_dto.rs) | `UserDto` | `Debug`, `Serialize`, `rename_all = "camelCase"`, `From<&users::Model>` | `MeResponse` |
| [`me_response.rs`](./me_response.rs) | `MeResponse` | `Debug`, `Serialize`, `rename_all = "camelCase"` (`user`, `role`) | `GET /api/v1/auth/me` |
| [`csrf_response.rs`](./csrf_response.rs) | `CsrfResponse` | `Debug`, `Serialize`, `rename_all = "camelCase"` (`csrfToken`) | `GET /api/v1/auth/csrf` |
