# Team Services (`src/services/v1/teams/`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`build_detail.rs`](./build_detail.rs) | `build_team_detail` | Builds `TeamDetailDto` (`joinCode` leader-only) |
| [`map_members.rs`](./map_members.rs) | `map_team_members` | Sorts members leader-first, then `joined_at ASC` |
| [`create.rs`](./create.rs) | `create_team` | Creates team inside event window with savepoint join-code retry and `TEAM_CREATED` audit |
| [`get_me.rs`](./get_me.rs) | `get_my_team` | Fetches caller's team (available after `end_at`; `joinCode` leader-only) |
| [`join.rs`](./join.rs) | `join_team` | Joins via join code under `FOR UPDATE` locking enforcing `max_team_size` |
| [`leave.rs`](./leave.rs) | `leave_team` | Leaves team (blocks leader with members; disbands solo leader) |
| [`update.rs`](./update.rs) | `update_team` | Leader rename, join-code rotation, and leadership transfer |
| [`remove_member.rs`](./remove_member.rs) | `remove_team_member` | Leader removes another member |
| [`disband.rs`](./disband.rs) | `disband_team` | Leader disbands team (cascades memberships) |
