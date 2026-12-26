//! Administrative response DTO for `PATCH /api/v1/admin/event`.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::event::EventSettingsDto;
use crate::models::event_settings;

/// Event settings response including audit metadata for root `ADMIN` callers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminEventSettingsDto {
    /// Public event settings and server-computed window state.
    #[serde(flatten)]
    pub event: EventSettingsDto,
    /// Creation timestamp of the singleton settings row.
    pub created_at: DateTime<FixedOffset>,
    /// User who created the singleton settings row.
    pub created_by: Option<Uuid>,
    /// User who last modified the singleton settings row.
    pub updated_by: Option<Uuid>,
}

impl AdminEventSettingsDto {
    /// Builds an [`AdminEventSettingsDto`] from a database model and authoritative `now`.
    pub fn from_model(model: event_settings::Model, now: DateTime<FixedOffset>) -> Self {
        let event = EventSettingsDto::from_model(&model, now);
        Self {
            event,
            created_at: model.created_at,
            created_by: model.created_by,
            updated_by: model.updated_by,
        }
    }
}
