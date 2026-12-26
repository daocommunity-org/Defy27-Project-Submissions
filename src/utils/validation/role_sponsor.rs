//! Shared role + `sponsor_id` pairing validator for allowlist creation and role changes.

use uuid::Uuid;

use crate::errors::{AppError, AppResult, FieldError};
use crate::models::enums::PlatformRole;

/// Rejects `ADMIN` target role and enforces:
/// - `SPONSOR` requires `sponsor_id = Some(...)`
/// - `PARTICIPANT` and `OC` require `sponsor_id = None`
pub fn validate_role_and_sponsor(role: PlatformRole, sponsor_id: Option<Uuid>) -> AppResult<()> {
    if role == PlatformRole::Admin {
        return Err(AppError::ValidationFailed {
            message: "ADMIN role cannot be assigned through the API".to_string(),
            fields: vec![FieldError {
                path: "role".to_string(),
                code: "disallowed_role".to_string(),
                message: "Must be PARTICIPANT, SPONSOR, or OC".to_string(),
            }],
        });
    }

    match (role, sponsor_id) {
        (PlatformRole::Sponsor, None) => Err(AppError::ValidationFailed {
            message: "sponsorId is required for SPONSOR role".to_string(),
            fields: vec![FieldError {
                path: "sponsorId".to_string(),
                code: "required".to_string(),
                message: "Select an existing sponsor organization for SPONSOR accounts".to_string(),
            }],
        }),
        (PlatformRole::Participant | PlatformRole::Oc, Some(_)) => {
            Err(AppError::ValidationFailed {
                message: "sponsorId is only valid for SPONSOR role".to_string(),
                fields: vec![FieldError {
                    path: "sponsorId".to_string(),
                    code: "unexpected".to_string(),
                    message: "Omit sponsorId for non-SPONSOR roles".to_string(),
                }],
            })
        }
        _ => Ok(()),
    }
}
