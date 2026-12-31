# Admin Handlers (`src/handlers/v1/admin/`)

Thin HTTP handlers delegating to `src/services/v1/admin/*`.

- [`event/`](./event/README.md) — `update_event_handler`.
- [`exports/`](./exports/README.md) — `export_teams_handler`, `export_projects_handler`.
- [`stats/`](./stats/README.md) — `get_admin_stats_handler`.
- [`users/`](./users/README.md) — `disable_user_handler`, `enable_user_handler`.
- [`projects/`](./projects/README.md) — `list_admin_projects_handler`, `get_admin_project_handler`, `assign_project_award_handler`, `remove_project_award_handler`, `disqualify_project_handler`, `reinstate_project_handler`.
- [`teams/`](./teams/README.md) — `list_admin_teams_handler`, `get_admin_team_handler`.
- [`tracks/`](./tracks/README.md) — `create_track_handler`, `update_track_handler`, `delete_track_handler`, `create_track_prize_handler`, `update_track_prize_handler`, `delete_track_prize_handler`.
- [`sponsors/`](./sponsors/README.md) — `list_sponsors_handler`, `get_sponsor_handler`, `create_sponsor_handler`, `update_sponsor_handler`.
- [`access/`](./access/README.md) — `list_access_handler`, `create_access_handler`, `import_access_handler`, `update_access_email_handler`, `update_access_role_handler`, `revoke_access_handler`, `restore_access_handler`.
