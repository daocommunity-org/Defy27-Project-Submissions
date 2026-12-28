# Project Repositories (`src/repositories/projects/`)

One-function-per-file SeaORM queries and mutations for `projects`, `project_sponsor_applications`, and `project_awards`, re-exported from [`mod.rs`](./mod.rs).

| File | Function | Description |
| :--- | :--- | :--- |
| [`filter.rs`](./filter.rs) | `ProjectListFilter` | Filter & pagination options across sponsor, admin/OC, and showcase listings. |
| [`find_by_id.rs`](./find_by_id.rs) | `find_project_by_id` | Looks up a project by UUID. |
| [`find_by_id_for_update.rs`](./find_by_id_for_update.rs) | `find_project_by_id_for_update` | Locks (`FOR UPDATE`) and fetches a project by UUID. |
| [`find_by_slug.rs`](./find_by_slug.rs) | `find_project_by_slug` | Case-insensitive slug lookup for the public showcase. |
| [`find_by_team_id.rs`](./find_by_team_id.rs) | `find_project_by_team_id` | Looks up a team's project by `team_id`. |
| [`find_by_team_id_for_update.rs`](./find_by_team_id_for_update.rs) | `find_project_by_team_id_for_update` | Locks (`FOR UPDATE`) and fetches a team's project. |
| [`has_submitted_referencing_track.rs`](./has_submitted_referencing_track.rs) | `has_submitted_project_referencing_track` | Returns `true` if any `SUBMITTED` project references a track as main track or sponsor application. |
| [`list_projects.rs`](./list_projects.rs) | `list_projects` | Paginated listing with parameterized status, track, sponsor, chain, award, and escaped `ILIKE` filters. |
| [`insert_project.rs`](./insert_project.rs) | `insert_project` | Inserts a new project draft. |
| [`update_project.rs`](./update_project.rs) | `update_project` | Updates an existing project row. |
| [`list_sponsor_apps.rs`](./list_sponsor_apps.rs) | `list_project_sponsor_applications` | Lists sponsor track applications ordered by `(created_at, id)`. |
| [`count_sponsor_apps_by_project_ids.rs`](./count_sponsor_apps_by_project_ids.rs) | `count_sponsor_apps_by_project_ids` | Batch counts sponsor track applications with SQL `GROUP BY`. |
| [`list_sponsor_apps_by_project_ids.rs`](./list_sponsor_apps_by_project_ids.rs) | `list_sponsor_apps_by_project_ids` | Batch loads sponsor apps with optional SQL-level `sponsor_id` scoping. |
| [`delete_sponsor_app.rs`](./delete_sponsor_app.rs) | `delete_project_sponsor_application_by_id` | Removes a single sponsor track application row by ID. |
| [`delete_sponsor_apps.rs`](./delete_sponsor_apps.rs) | `delete_project_sponsor_applications` | Clears all sponsor track applications for a project. |
| [`insert_sponsor_app.rs`](./insert_sponsor_app.rs) | `insert_project_sponsor_application` | Inserts a sponsor track application row. |
| [`update_sponsor_app.rs`](./update_sponsor_app.rs) | `update_project_sponsor_application` | Updates an existing sponsor application row in place (preserves ID & creation metadata). |
| [`insert_award.rs`](./insert_award.rs) | `insert_project_award` | Inserts a winner prize tag row into `project_awards`. |
| [`delete_award.rs`](./delete_award.rs) | `delete_project_award` | Removes an award linking `(project_id, prize_id)`. |
| [`list_awards_by_project_ids.rs`](./list_awards_by_project_ids.rs) | `list_awards_by_project_ids` | Batch loads assigned awards for multiple projects. |
