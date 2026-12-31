# Team DTOs (`src/dto/v1/teams/`)

| File | Item | Purpose |
| :--- | :--- | :--- |
| [`team_member_dto.rs`](./team_member_dto.rs) | `TeamMemberDto` | Member profile DTO shared by participant and admin views |
| [`team_detail_dto.rs`](./team_detail_dto.rs) | `TeamDetailDto` | Participant team detail (`joinCode` present only for leader) |
| [`create_team_request.rs`](./create_team_request.rs) | `CreateTeamRequest` | Create team payload (`name` `1..=80` chars) |
| [`join_team_request.rs`](./join_team_request.rs) | `JoinTeamRequest` | Join team payload (`joinCode` `1..=32` chars) |
| [`update_team_request.rs`](./update_team_request.rs) | `UpdateTeamRequest` | Leader update payload (`name`, `rotateJoinCode`, `leaderId`) |
