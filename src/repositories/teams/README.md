# Teams Repository (`src/repositories/teams/`)

SeaORM queries, row locks, and batch member loading for `teams` and `team_members`.

| File | Export | Purpose |
| :--- | :--- | :--- |
| [`admin_filter.rs`](./admin_filter.rs) | `AdminTeamFilter` | Filter struct for OC/Admin paginated team listings |
| [`count_members.rs`](./count_members.rs) | `count_team_members` | Counts members in a team |
| [`count_members_by_team_ids.rs`](./count_members_by_team_ids.rs) | `count_members_by_team_ids` | Batch counts team members with SQL `GROUP BY` |
| [`delete_member.rs`](./delete_member.rs) | `delete_team_member` | Removes a single member from a team |
| [`delete_team.rs`](./delete_team.rs) | `delete_team` | Deletes a team (cascades `team_members`) |
| [`find_member_by_user_id.rs`](./find_member_by_user_id.rs) | `find_member_by_user_id` | Looks up a user's team membership |
| [`find_team_by_id.rs`](./find_team_by_id.rs) | `find_team_by_id` | Fetches a team by ID |
| [`find_team_by_id_for_update.rs`](./find_team_by_id_for_update.rs) | `find_team_by_id_for_update` | Fetches a team with `FOR UPDATE` locking |
| [`find_team_by_join_code_for_update.rs`](./find_team_by_join_code_for_update.rs) | `find_team_by_join_code_for_update` | Locks and fetches a team by join code |
| [`find_team_by_name.rs`](./find_team_by_name.rs) | `find_team_by_name` | Case-insensitive trimmed team name lookup |
| [`insert_member.rs`](./insert_member.rs) | `insert_team_member` | Inserts a team membership row |
| [`insert_team.rs`](./insert_team.rs) | `insert_team` | Inserts a team row |
| [`list_admin_teams.rs`](./list_admin_teams.rs) | `list_admin_teams` | Paginated OC/Admin search across team name, join code, and member email/name |
| [`list_members_with_users.rs`](./list_members_with_users.rs) | `list_team_members_with_users` | Zero-N+1 batch lookup of team members joined with user profiles |
| [`list_teams_by_ids.rs`](./list_teams_by_ids.rs) | `list_teams_by_ids` | Batch loads teams by UUIDs |
| [`update_team.rs`](./update_team.rs) | `update_team` | Updates a team row |
