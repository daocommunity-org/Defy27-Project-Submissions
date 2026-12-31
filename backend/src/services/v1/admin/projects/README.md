# Admin & OC Project Services (`src/services/v1/admin/projects/`)

Business logic for `/api/v1/admin/projects*`.

| File | Function | Description |
| :--- | :--- | :--- |
| [`list.rs`](./list.rs) | `list_admin_projects` | Lists all projects across all statuses for `OC` and root `ADMIN`. |
| [`get.rs`](./get.rs) | `get_admin_project` | Returns full unrestricted project detail. |
| [`assign_award.rs`](./assign_award.rs) | `assign_project_award` | Root `ADMIN` transaction awarding a `track_prizes.id` to a `SUBMITTED` project. |
| [`remove_award.rs`](./remove_award.rs) | `remove_project_award` | Root `ADMIN` transaction removing an assigned award. |
| [`disqualify.rs`](./disqualify.rs) | `disqualify_project` | Root `ADMIN` audited disqualification (`DISQUALIFIED`). |
| [`reinstate.rs`](./reinstate.rs) | `reinstate_project` | Root `ADMIN` audited reinstatement (`SUBMITTED` or `DRAFT`). |
