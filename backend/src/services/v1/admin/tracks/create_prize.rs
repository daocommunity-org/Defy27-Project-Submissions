//! Adds a prize tier under a hackathon track (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::tracks::CreateTrackPrizeRequest;
use crate::dto::v1::tracks::TrackPrizeDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::track_prizes;
use crate::repositories::tracks as tracks_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{validate_optional_text, validate_trimmed_required};

/// Creates a prize under `track_id` (locking parent track `FOR UPDATE`) and logs `TRACK_PRIZE_CREATED`.
pub async fn create_track_prize(
    state: &AppState,
    auth: &AuthContext,
    track_id: Uuid,
    req: CreateTrackPrizeRequest,
) -> AppResult<TrackPrizeDto> {
    let mut fields = Vec::new();
    let prize_name = validate_trimmed_required(Some(req.prize_name), "prizeName", 120, &mut fields);
    let prize = validate_trimmed_required(Some(req.prize), "prize", 200, &mut fields);
    let description = validate_optional_text(req.description, "description", 1000, &mut fields);
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid track prize payload".to_string(),
            fields,
        });
    }
    let prize_name = prize_name.expect("validated required prizeName");
    let prize = prize.expect("validated required prize");
    let display_order = req.display_order.unwrap_or(0);

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;
    let now = Utc::now().fixed_offset();

    let track = tracks_repo::find_track_by_id_for_update(&txn, track_id)
        .await?
        .ok_or_else(|| AppError::NotFound("track not found".to_string()))?;

    if tracks_repo::find_prize_by_track_and_name(&txn, track.id, &prize_name)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "prize name already exists in this track".to_string(),
        ));
    }

    let created = tracks_repo::insert_prize(
        &txn,
        track_prizes::ActiveModel {
            id: Set(Uuid::new_v4()),
            track_id: Set(track.id),
            prize_name: Set(prize_name),
            prize: Set(prize),
            description: Set(description),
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
            AppError::Conflict("prize name already exists in this track".to_string())
        } else {
            AppError::Database(err)
        }
    })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TRACK_PRIZE_CREATED",
        "track_prizes",
        Some(created.id),
        None,
        json!({
            "trackId": created.track_id,
            "prizeName": &created.prize_name,
            "prize": &created.prize,
            "displayOrder": created.display_order,
        }),
    )
    .await?;

    txn.commit().await?;
    Ok(TrackPrizeDto::from(created))
}
