# Project Repositories (`src/repositories/projects/`)

One-function-per-file SeaORM queries and mutations for `projects` and `project_sponsor_applications`, re-exported from [`mod.rs`](./mod.rs).

| File | Function | Description |
| :--- | :--- | :--- |
| [`find_by_team_id.rs`](./find_by_team_id.rs) | `find_project_by_team_id` | Looks up a team's project by `team_id`. |
| [`find_by_team_id_for_update.rs`](./find_by_team_id_for_update.rs) | `find_project_by_team_id_for_update` | Locks (`FOR UPDATE`) and fetches a team's project. |
| [`insert_project.rs`](./insert_project.rs) | `insert_project` | Inserts a new project draft. |
| [`update_project.rs`](./update_project.rs) | `update_project` | Updates an existing project row. |
| [`list_sponsor_apps.rs`](./list_sponsor_apps.rs) | `list_project_sponsor_applications` | Lists sponsor track applications ordered by `(created_at, id)`. |
| [`delete_sponsor_app.rs`](./delete_sponsor_app.rs) | `delete_project_sponsor_application_by_id` | Removes a single sponsor track application row by ID. |
| [`delete_sponsor_apps.rs`](./delete_sponsor_apps.rs) | `delete_project_sponsor_applications` | Clears all sponsor track applications for a project. |
| [`insert_sponsor_app.rs`](./insert_sponsor_app.rs) | `insert_project_sponsor_application` | Inserts a sponsor track application row. |
| [`update_sponsor_app.rs`](./update_sponsor_app.rs) | `update_project_sponsor_application` | Updates an existing sponsor application row in place (preserves ID & creation metadata). |
