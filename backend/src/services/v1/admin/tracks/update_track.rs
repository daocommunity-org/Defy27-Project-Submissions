//! Updates a hackathon track (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::UpdateTrackRequest;
use crate::dto::v1::tracks::TrackDto;
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::tracks;
use crate::repositories::projects as projects_repo;
use crate::repositories::sponsors as sponsors_repo;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::v1::tracks::build_track_dto;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{
    validate_nullable_text, validate_string_list, validate_track_kind_and_sponsor,
    validate_track_resources, validate_trimmed_required,
};

/// Partially updates a track under `FOR UPDATE` locking, validates the effective
/// `(kind, sponsorId)` invariant, and records `TRACK_UPDATED`.
pub async fn update_track(
    state: &AppState,
    auth: &AuthContext,
    track_id: Uuid,
    req: UpdateTrackRequest,
) -> AppResult<TrackDto> {
    if req.name.is_none()
        && req.kind.is_none()
        && req.sponsor_id.is_none()
        && req.description.is_none()
        && req.qualification_requirements.is_none()
        && req.extra_points.is_none()
        && req.resources.is_none()
        && req.display_order.is_none()
    {
        return Err(AppError::ValidationFailed {
            message: "At least one update field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide name, kind, sponsorId, description, qualificationRequirements, extraPoints, resources, or displayOrder".to_string(),
            }],
        });
    }

    let mut fields = Vec::new();
    let next_name = validate_trimmed_required(req.name, "name", 120, &mut fields);
    let next_description =
        validate_nullable_text(req.description, "description", 10_000, &mut fields);
    let next_qualification_requirements = req.qualification_requirements.map(|items| {
        validate_string_list(items, "qualificationRequirements", 20, 500, &mut fields)
    });
    let next_extra_points = req
        .extra_points
        .map(|items| validate_string_list(items, "extraPoints", 20, 500, &mut fields));
    let next_resources = req
        .resources
        .map(|items| validate_track_resources(items, &mut fields));
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid track update payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;
    let now = Utc::now().fixed_offset();

    let existing = tracks_repo::find_track_by_id_for_update(&txn, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    let effective_kind = req.kind.unwrap_or(existing.kind);
    let effective_sponsor_id = req.sponsor_id.unwrap_or(existing.sponsor_id);
    validate_track_kind_and_sponsor(effective_kind, effective_sponsor_id)?;

    if (effective_kind != existing.kind || effective_sponsor_id != existing.sponsor_id)
        && projects_repo::has_submitted_project_referencing_track(&txn, existing.id).await?
    {
        return Err(AppError::Conflict(
            "cannot change track kind or sponsor organization while submitted projects reference this track"
                .to_string(),
        ));
    }

    let sponsor = match effective_sponsor_id {
        Some(sid) => Some(
            sponsors_repo::find_sponsor_by_id(&txn, sid)
                .await?
                .ok_or_else(|| AppError::NotFound("sponsor organization not found".to_string()))?,
        ),
        None => None,
    };

    if let Some(ref name) = next_name
        && tracks_repo::find_track_by_name(&txn, name)
            .await?
            .is_some_and(|found| found.id != existing.id)
    {
        return Err(AppError::Conflict("track name already exists".to_string()));
    }

    let mut changed_fields: Vec<&'static str> = Vec::new();
    let mut active: tracks::ActiveModel = existing.into();

    if let Some(name) = next_name {
        active.name = Set(name);
        changed_fields.push("name");
    }
    if req.kind.is_some() {
        active.kind = Set(effective_kind);
        changed_fields.push("kind");
    }
    if req.sponsor_id.is_some() {
        active.sponsor_id = Set(effective_sponsor_id);
        changed_fields.push("sponsorId");
    }
    if let Some(description) = next_description {
        active.description = Set(description);
        changed_fields.push("description");
    }
    if let Some(qualification_requirements) = next_qualification_requirements {
        active.qualification_requirements = Set(json!(qualification_requirements));
        changed_fields.push("qualificationRequirements");
    }
    if let Some(extra_points) = next_extra_points {
        active.extra_points = Set(json!(extra_points));
        changed_fields.push("extraPoints");
    }
    if let Some(resources) = next_resources {
        active.resources = Set(json!(resources));
        changed_fields.push("resources");
    }
    if let Some(display_order) = req.display_order {
        active.display_order = Set(display_order);
        changed_fields.push("displayOrder");
    }

    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = tracks_repo::update_track(&txn, active)
        .await
        .map_err(|err| {
            if is_unique_violation(&err) {
                AppError::Conflict("track name already exists".to_string())
            } else {
                AppError::Database(err)
            }
        })?;

    let prizes = tracks_repo::list_prizes_by_track_ids(&txn, &[updated.id]).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_UPDATED",
        "tracks",
        Some(updated.id),
        None,
        json!({ "changedFields": changed_fields }),
    )
    .await?;

    txn.commit().await?;

    Ok(build_track_dto(updated, sponsor, prizes))
}
