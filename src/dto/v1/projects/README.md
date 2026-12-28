# Project DTOs (`src/dto/v1/projects/`)

Request and response DTOs for `/api/v1/projects`:

| File | Type | Purpose |
| :--- | :--- | :--- |
| [`gallery_image_dto.rs`](./gallery_image_dto.rs) | `GalleryImageDto` | Gallery screenshot URL + optional caption. |
| [`tech_stack_dto.rs`](./tech_stack_dto.rs) | `TechStackDto` | 6-category tech stack (`languages`, `frameworks`, `web3Tech`, `aiAndMl`, `databasesAndInfra`, `otherTools`). |
| [`deployment_dto.rs`](./deployment_dto.rs) | `DeploymentDto` | Smart contract deployment (`contractName`, `contractAddress`, `chain`, `network`, optional `explorerUrl`). |
| [`sponsor_application_dto.rs`](./sponsor_application_dto.rs) | `SponsorApplicationDto` | Persisted sponsor application response item. |
| [`sponsor_application_input.rs`](./sponsor_application_input.rs) | `SponsorApplicationInput` | Sponsor application write item inside `PATCH /me`. |
| [`project_completion_dto.rs`](./project_completion_dto.rs) | `ProjectCompletionDto` | Submission readiness checklist (`readyToSubmit`, `missingFields`). |
| [`project_detail_dto.rs`](./project_detail_dto.rs) | `ProjectDetailDto` | Complete multi-step project response. |
| [`create_project_request.rs`](./create_project_request.rs) | `CreateProjectRequest` | Creates team's single `DRAFT` project. |
| [`update_project_request.rs`](./update_project_request.rs) | `UpdateProjectRequest` | Partial step save with `expectedRevision`. |
| [`submit_project_request.rs`](./submit_project_request.rs) | `SubmitProjectRequest` | Transitions `DRAFT -> SUBMITTED` with `expectedRevision`. |
