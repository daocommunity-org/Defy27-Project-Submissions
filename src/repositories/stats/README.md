# Stats Repositories (`src/repositories/stats/`)

Aggregate-only PostgreSQL queries for `/api/v1/admin/stats` and `/api/v1/sponsor/stats`.

| File | Exports | Description |
| :--- | :--- | :--- |
| [`allowlist_stats.rs`](./allowlist_stats.rs) | `AllowlistRoleCountRow`, `get_allowlist_role_counts` | Active, revoked, and registered-active allowlist counts per role. |
| [`team_stats.rs`](./team_stats.rs) | `TeamStatsRow`, `get_team_stats_row` | Total, valid-size, invalid-size teams and total member count. |
| [`project_stats.rs`](./project_stats.rs) | `ProjectCountsRow`, `TrackProjectCountRow`, `get_project_counts_row`, `get_track_project_counts` | Status counts, award totals, and per-track submitted project counts. |
| [`sponsor_stats.rs`](./sponsor_stats.rs) | `SponsorOverviewRow`, `SponsorTrackStatRow`, `get_sponsor_overview_row`, `get_sponsor_track_stats` | Sponsor-org-scoped submitted applicant counts and average feedback ratings (`1..=10`). |
