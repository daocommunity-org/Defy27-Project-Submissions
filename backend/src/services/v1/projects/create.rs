//! Creates the authenticated participant's team project draft (`POST /api/v1/projects`).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::projects::{CreateProjectRequest, ProjectDetailDto, TechStackDto};
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::projects;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::v1::projects::build_project_detail;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::projects::generate_project_slug;
use crate::utils::validation::validate_trimmed_required;

const MAX_SLUG_RETRIES: usize = 5;

/// Creates the team's single `DRAFT` project inside the open event window and logs `PROJECT_CREATED`.
pub async fn create_project(
    state: &AppState,
    auth: &AuthContext,
    req: CreateProjectRequest,
) -> AppResult<ProjectDetailDto> {
    let mut fields = Vec::new();
    let name = validate_trimmed_required(req.name, "name", 80, &mut fields);
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid project payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    assert_event_window_open(&txn, now).await?;

    let membership = teams_repo::find_member_by_user_id(&txn, auth.user.id)
        .await?
        .ok_or_else(|| AppError::Forbidden("join or create a team first".to_string()))?;

    let team = teams_repo::find_team_by_id_for_update(&txn, membership.team_id)
        .await?
        .ok_or_else(|| AppError::Forbidden("join or create a team first".to_string()))?;

    // Re-verify membership after acquiring the team lock to prevent TOCTOU leave/kick races.
    let current_member = teams_repo::find_member_by_user_id(&txn, auth.user.id).await?;
    if !current_member.is_some_and(|m| m.team_id == team.id) {
        return Err(AppError::Forbidden(
            "join or create a team first".to_string(),
        ));
    }

    if projects_repo::find_project_by_team_id(&txn, team.id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "your team already has a project".to_string(),
        ));
    }

    let empty_stack = serde_json::to_value(TechStackDto::default())
        .map_err(|e| AppError::Internal(format!("failed to serialize default tech stack: {e}")))?;

    let mut created: Option<projects::Model> = None;
    for attempt in 0..MAX_SLUG_RETRIES {
        let sp = txn.begin().await?;
        let slug = generate_project_slug(name.as_deref());
        let res = projects_repo::insert_project(
            &sp,
            projects::ActiveModel {
                id: Set(Uuid::new_v4()),
                team_id: Set(team.id),
                slug: Set(slug),
                status: Set(ProjectStatus::Draft),
                revision: Set(0),
                name: Set(name.clone()),
                tagline: Set(None),
                description: Set(None),
                how_its_made: Set(None),
                main_track_id: Set(None),
                source_code_url: Set(None),
                live_demo_url: Set(None),
                pitch_deck_url: Set(None),
                logo_url: Set(None),
                cover_image_url: Set(None),
                gallery_images: Set(json!([])),
                demo_video_url: Set(None),
                tech_stack: Set(empty_stack.clone()),
                chains: Set(json!([])),
                deployments: Set(json!([])),
                submitted_at: Set(None),
                submitted_snapshot: Set(None),
                disqualified_at: Set(None),
                disqualification_reason: Set(None),
                created_at: Set(now),
                created_by: Set(auth.user.id),
                updated_at: Set(now),
                updated_by: Set(None),
            },
        )
        .await;

        match res {
            Ok(project) => {
                sp.commit().await?;
                created = Some(project);
                break;
            }
            Err(err) if is_unique_violation(&err) => {
                sp.rollback().await?;
                if projects_repo::find_project_by_team_id(&txn, team.id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::Conflict(
                        "your team already has a project".to_string(),
                    ));
                }
                if attempt + 1 == MAX_SLUG_RETRIES {
                    return Err(AppError::Internal(
                        "failed to allocate unique project slug".to_string(),
                    ));
                }
            }
            Err(err) => {
                sp.rollback().await?;
                return Err(AppError::Database(err));
            }
        }
    }

    let project = created.expect("loop either broke with project or returned err");
    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_CREATED",
        "projects",
        Some(project.id),
        None,
        json!({ "teamId": team.id, "slug": &project.slug }),
    )
    .await?;

    txn.commit().await?;
    Ok(build_project_detail(project, Vec::new()))
}
