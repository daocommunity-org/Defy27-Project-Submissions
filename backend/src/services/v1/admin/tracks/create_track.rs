//! Creates a `MAIN` or `SPONSOR` hackathon track (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::CreateTrackRequest;
use crate::dto::v1::tracks::TrackDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::tracks;
use crate::repositories::sponsors as sponsors_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::v1::tracks::build_track_dto;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{
    validate_optional_text, validate_string_list, validate_track_kind_and_sponsor,
    validate_track_resources, validate_trimmed_required,
};

/// Creates a new track, verifies sponsor linkage/existence, enforces unique name, and logs `TRACK_CREATED`.
pub async fn create_track(
    state: &AppState,
    auth: &AuthContext,
    req: CreateTrackRequest,
) -> AppResult<TrackDto> {
    validate_track_kind_and_sponsor(req.kind, req.sponsor_id)?;

    let mut fields = Vec::new();
    let name = validate_trimmed_required(Some(req.name), "name", 120, &mut fields);
    let description = validate_optional_text(req.description, "description", 10_000, &mut fields);
    let qualification_requirements = validate_string_list(
        req.qualification_requirements,
        "qualificationRequirements",
        20,
        500,
        &mut fields,
    );
    let extra_points = validate_string_list(req.extra_points, "extraPoints", 20, 500, &mut fields);
    let resources = validate_track_resources(req.resources, &mut fields);
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid track payload".to_string(),
            fields,
        });
    }
    let name = name.expect("validated required name");
    let display_order = req.display_order.unwrap_or(0);

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;
    let now = Utc::now().fixed_offset();

    let sponsor = match req.sponsor_id {
        Some(sid) => Some(
            sponsors_repo::find_sponsor_by_id(&txn, sid)
                .await?
                .ok_or_else(|| AppError::NotFound("sponsor organization not found".to_string()))?,
        ),
        None => None,
    };

    if tracks_repo::find_track_by_name(&txn, &name)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("track name already exists".to_string()));
    }

    let created = tracks_repo::insert_track(
        &txn,
        tracks::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(name.clone()),
            kind: Set(req.kind),
            sponsor_id: Set(req.sponsor_id),
            description: Set(description),
            qualification_requirements: Set(json!(qualification_requirements)),
            extra_points: Set(json!(extra_points)),
            resources: Set(json!(resources)),
            display_order: Set(display_order),
            created_at: Set(now),
            created_by: Set(auth.user.id),
            updated_at: Set(now),
            updated_by: Set(None),
        },
    )
    .await
    .map_err(|err| {
        if is_unique_violation(&err) {
            AppError::Conflict("track name already exists".to_string())
        } else {
            AppError::Database(err)
        }
    })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_CREATED",
        "tracks",
        Some(created.id),
        None,
        json!({
            "name": &created.name,
            "kind": created.kind,
            "sponsorId": created.sponsor_id,
            "displayOrder": created.display_order,
            "qualificationRequirementCount": created.qualification_requirements.as_array().map_or(0, Vec::len),
            "extraPointCount": created.extra_points.as_array().map_or(0, Vec::len),
            "resourceCount": created.resources.as_array().map_or(0, Vec::len),
        }),
    )
    .await?;

    txn.commit().await?;

    Ok(build_track_dto(created, sponsor, Vec::new()))
}
