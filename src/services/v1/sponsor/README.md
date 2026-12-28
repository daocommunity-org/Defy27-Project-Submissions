# Sponsor Portal Services (`src/services/v1/sponsor/`)

Business logic for `/api/v1/sponsor/projects*`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `list_sponsor_projects` | Lists all `SUBMITTED` projects with SQL-scoped `mySponsorApplications` and competitor `trackId` `403` guard. |
| [`get_project.rs`](./get_project.rs) | `get_sponsor_project` | Fetches a `SUBMITTED` project's detail scoped strictly to the caller's sponsor org. |
