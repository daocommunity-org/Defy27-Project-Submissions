//! Cross-field invariant validator for singleton `event_settings`.

use chrono::{DateTime, FixedOffset};

use crate::errors::FieldError;

/// Upper bound enforced for `min_team_size` and `max_team_size`.
pub const MAX_TEAM_SIZE_CAP: i32 = 20;

/// Checks `start_at < end_at`, `showcase_release_at >= end_at`, and
/// `1 <= min_team_size <= max_team_size <= MAX_TEAM_SIZE_CAP`, collecting all
/// violations into `fields`.
pub fn validate_event_invariants(
    start_at: DateTime<FixedOffset>,
    end_at: DateTime<FixedOffset>,
    showcase_release_at: DateTime<FixedOffset>,
    min_team_size: i32,
    max_team_size: i32,
    fields: &mut Vec<FieldError>,
) {
    if start_at >= end_at {
        fields.push(FieldError {
            path: "endAt".to_string(),
            code: "range".to_string(),
            message: "Must be strictly after startAt".to_string(),
        });
    }
    if showcase_release_at < end_at {
        fields.push(FieldError {
            path: "showcaseReleaseAt".to_string(),
            code: "range".to_string(),
            message: "Must be on or after endAt".to_string(),
        });
    }
    if !(1..=MAX_TEAM_SIZE_CAP).contains(&min_team_size) {
        fields.push(FieldError {
            path: "minTeamSize".to_string(),
            code: "range".to_string(),
            message: format!("Must be between 1 and {MAX_TEAM_SIZE_CAP}"),
        });
    }
    if !(1..=MAX_TEAM_SIZE_CAP).contains(&max_team_size) {
        fields.push(FieldError {
            path: "maxTeamSize".to_string(),
            code: "range".to_string(),
            message: format!("Must be between 1 and {MAX_TEAM_SIZE_CAP}"),
        });
    }
    if min_team_size > max_team_size {
        fields.push(FieldError {
            path: "maxTeamSize".to_string(),
            code: "range".to_string(),
            message: "Must be greater than or equal to minTeamSize".to_string(),
        });
    }
}
