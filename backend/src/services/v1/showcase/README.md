# Public Showcase Services (`src/services/v1/showcase/`)

Business logic for `/api/v1/showcase/projects*`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `list_showcase_projects` | Lists `SUBMITTED` projects once `now >= showcase_release_at`. |
| [`get_project.rs`](./get_project.rs) | `get_showcase_project_by_slug` | Fetches a `SUBMITTED` project by case-insensitive slug once showcase is open. |
