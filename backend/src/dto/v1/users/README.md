# User Profile DTOs (`src/dto/v1/users/`)

Request and response DTOs for `/api/v1/users`:

| File | Purpose |
| :--- | :--- |
| [`sponsor_summary_dto.rs`](./sponsor_summary_dto.rs) | `SponsorSummaryDto` embedded on `SPONSOR` profiles (`id`, `name`, `logoUrl`, `description`, `websiteUrl`). |
| [`my_profile_dto.rs`](./my_profile_dto.rs) | `MyProfileDto` returned by `GET` and `PATCH /api/v1/users/me` (includes private `email`, `role`, optional `sponsor`, and timestamps). |
| [`public_profile_dto.rs`](./public_profile_dto.rs) | `PublicProfileDto` returned by public `GET /api/v1/users/{user_id}` (omits private `email`, `disabledAt`, and actor UUIDs). |
| [`update_my_profile_request.rs`](./update_my_profile_request.rs) | `UpdateMyProfileRequest` for `PATCH /api/v1/users/me` (`deny_unknown_fields`, nullable URLs distinguishing omitted vs `null`). |
