//! Updates a prize tier under a hackathon track (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::UpdateTrackPrizeRequest;
use crate::dto::v1::tracks::TrackPrizeDto;
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::track_prizes;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{validate_nullable_text, validate_trimmed_required};

/// Partially updates a prize scoped to `(track_id, prize_id)` and logs `TRACK_PRIZE_UPDATED`.
pub async fn update_track_prize(
    state: &AppState,
    auth: &AuthContext,
    track_id: Uuid,
    prize_id: Uuid,
    req: UpdateTrackPrizeRequest,
) -> AppResult<TrackPrizeDto> {
    if req.prize_name.is_none()
        && req.prize.is_none()
        && req.description.is_none()
        && req.display_order.is_none()
    {
        return Err(AppError::ValidationFailed {
            message: "At least one update field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide prizeName, prize, description, or displayOrder".to_string(),
            }],
        });
    }

    let mut fields = Vec::new();
    let next_prize_name = validate_trimmed_required(req.prize_name, "prizeName", 120, &mut fields);
    let next_prize = validate_trimmed_required(req.prize, "prize", 200, &mut fields);
    let next_description =
        validate_nullable_text(req.description, "description", 1000, &mut fields);
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid track prize update payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;
    let now = Utc::now().fixed_offset();

    let track = tracks_repo::find_track_by_id_for_update(&txn, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    let existing = tracks_repo::find_prize_by_id_and_track_for_update(&txn, track.id, prize_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track prize not found".to_string()))?;

    if let Some(ref prize_name) = next_prize_name
        && tracks_repo::find_prize_by_track_and_name(&txn, track.id, prize_name)
            .await?
            .is_some_and(|found| found.id != existing.id)
    {
        return Err(AppError::Conflict(
            "prize name already exists in this track".to_string(),
        ));
    }

    let mut changed_fields: Vec<&'static str> = Vec::new();
    let mut active: track_prizes::ActiveModel = existing.into();

    if let Some(prize_name) = next_prize_name {
        active.prize_name = Set(prize_name);
        changed_fields.push("prizeName");
    }
    if let Some(prize) = next_prize {
        active.prize = Set(prize);
        changed_fields.push("prize");
    }
    if let Some(description) = next_description {
        active.description = Set(description);
        changed_fields.push("description");
    }
    if let Some(display_order) = req.display_order {
        active.display_order = Set(display_order);
        changed_fields.push("displayOrder");
    }

    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = tracks_repo::update_prize(&txn, active)
        .await
        .map_err(|err| {
            if is_unique_violation(&err) {
                AppError::Conflict("prize name already exists in this track".to_string())
            } else {
                AppError::Database(err)
            }
        })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_PRIZE_UPDATED",
        "track_prizes",
        Some(updated.id),
        None,
        json!({ "trackId": updated.track_id, "changedFields": changed_fields }),
    )
    .await?;

    txn.commit().await?;
    Ok(TrackPrizeDto::from(updated))
}
