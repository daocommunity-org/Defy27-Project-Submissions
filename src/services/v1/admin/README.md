# v1 Admin Services (`src/services/v1/admin/`)

Versioned administrative business logic for `/api/v1/admin/*`.

- [`event/`](./event/README.md) — `update_event_settings`.
- [`exports/`](./exports/README.md) — `export_teams_csv`, `export_projects_csv`.
- [`stats/`](./stats/README.md) — `get_admin_stats`.
- [`users/`](./users/README.md) — `disable_user`, `enable_user`.
- [`projects/`](./projects/README.md) — `list_admin_projects`, `get_admin_project`, `get_admin_project_with_conn`, `assign_project_award`, `remove_project_award`, `disqualify_project`, `reinstate_project`.
- [`teams/`](./teams/README.md) — `list_admin_teams`, `get_admin_team`.
- [`tracks/`](./tracks/README.md) — `create_track`, `update_track`, `delete_track`, `create_track_prize`, `update_track_prize`, `delete_track_prize`.
- [`sponsors/`](./sponsors/README.md) — `list_sponsors`, `get_sponsor`, `create_sponsor`, `update_sponsor`.
- [`access/`](./access/README.md) — `list_access`, `create_access`, `import_access`, `update_access_email`, `update_access_role`, `revoke_access`, `restore_access`.
