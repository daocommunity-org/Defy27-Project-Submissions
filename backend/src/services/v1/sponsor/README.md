# Sponsor Portal Services (`src/services/v1/sponsor/`)

Business logic for `/api/v1/sponsor/projects*`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`list_projects.rs`](./list_projects.rs) | `list_sponsor_projects` | Lists all `SUBMITTED` projects with SQL-scoped `mySponsorApplications` and competitor `trackId` `403` guard. |
| [`get_project.rs`](./get_project.rs) | `get_sponsor_project` | Fetches a `SUBMITTED` project's detail scoped strictly to the caller's sponsor org. |
| [`stats.rs`](./stats.rs) | `get_sponsor_stats` | Aggregates submitted totals and per-track feedback rating averages strictly for the caller's sponsor org. |
| [`export_projects_csv.rs`](./export_projects_csv.rs) | `export_sponsor_projects_csv` | Exports submitted projects CSV with caller-org-only apps/feedback and formula neutralization. |
