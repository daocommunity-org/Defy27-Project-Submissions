# Project Services (`src/services/v1/projects/`)

Business logic for `/api/v1/projects`:

| File | Function | Description |
| :--- | :--- | :--- |
| [`create.rs`](./create.rs) | `create_project` | Creates team's single `DRAFT` with `SAVEPOINT` slug collision retries. |
| [`get_me.rs`](./get_me.rs) | `get_my_project` | Loads caller's team project and completion checklist (works after `endAt`). |
| [`update_me.rs`](./update_me.rs) | `update_my_project` | Multi-step partial update with `expectedRevision` locking and submitted-state validity rollback. |
| [`submit.rs`](./submit.rs) | `submit_my_project` | Checks team size and readiness across Steps 1–5, recording each valid submission while preserving the first submission time. |
| [`build_detail.rs`](./build_detail.rs) | `build_project_detail` | Assembles `ProjectDetailDto` + computed `completion` checklist. |
| [`validate_readiness.rs`](./validate_readiness.rs) | `collect_submission_readiness_errors` | Enforces all required-on-submit rules across Steps 1–5. |
| [`validate_gallery.rs`](./validate_gallery.rs) | `normalize_gallery_images` | Validates `0..=6` gallery images (`https://` URL + optional caption). |
| [`validate_tech_stack.rs`](./validate_tech_stack.rs) | `normalize_tech_stack` | Normalizes the 6 tech stack tag categories. |
| [`validate_deployments.rs`](./validate_deployments.rs) | `normalize_deployments` | Validates `0..=15` smart contract deployments. |
| [`validate_sponsor_apps.rs`](./validate_sponsor_apps.rs) | `normalize_sponsor_applications` | Validates `0..=10` distinct sponsor track applications. |
| [`normalized_sponsor_app.rs`](./normalized_sponsor_app.rs) | `NormalizedSponsorApp` | Validated sponsor application payload passed to persistence. |
| [`hydrate_awards.rs`](./hydrate_awards.rs) | `load_awards_by_project_ids` | Batch loads winner prize tags grouped by `project_id`. |
| [`hydrate_sponsor_apps.rs`](./hydrate_sponsor_apps.rs) | `load_enriched_sponsor_apps_by_project_ids` | Batch loads sponsor apps with optional SQL `sponsor_id` scoping. |
| [`hydrate_tracks.rs`](./hydrate_tracks.rs) | `load_track_summaries_by_ids` | Batch loads track summaries keyed by track UUID. |
| [`map_public_members.rs`](./map_public_members.rs) | `map_public_team_members` | Converts team member pairs into public DTOs (omits `email`). |
| [`validate_filter_text.rs`](./validate_filter_text.rs) | `reject_nul_in_project_filters` | Rejects NUL bytes in optional `q` and `chain` filters. |
