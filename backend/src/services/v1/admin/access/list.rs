//! Lists allowlist entries scoped strictly by the caller's role (`OC` vs `ADMIN`).

use crate::dto::v1::admin::access::{
    AccessEntryDto, AccessStatusFilter, ListAccessQuery, ListAccessResponse,
};
use crate::dto::v1::common::PaginationDto;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::RolePolicy;
use crate::models::enums::PlatformRole;
use crate::repositories::auth::{self as auth_repo, AllowlistFilter};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Returns a paginated list of `allowlist` entries visible to `auth.role`.
pub async fn list_access(
    state: &AppState,
    auth: &AuthContext,
    query: ListAccessQuery,
) -> AppResult<ListAccessResponse> {
    validate_pagination(query.page, query.limit)?;

    if let Some(target_role) = query.role {
        RolePolicy::ensure_can_view_role(auth.role, target_role)?;
    }

    let allowed_roles = match auth.role {
        PlatformRole::Admin => vec![
            PlatformRole::Participant,
            PlatformRole::Sponsor,
            PlatformRole::Oc,
        ],
        PlatformRole::Oc => vec![PlatformRole::Participant, PlatformRole::Sponsor],
        _ => {
            return Err(crate::errors::AppError::Forbidden(
                "insufficient role to list allowlist".to_string(),
            ));
        }
    };

    let is_active = query.status.map(|s| match s {
        AccessStatusFilter::Active => true,
        AccessStatusFilter::Revoked => false,
    });

    let (items, total) = auth_repo::list_allowlist(
        &state.db,
        &AllowlistFilter {
            q: query.q,
            allowed_roles,
            role: query.role,
            is_active,
            registered: query.registered,
            sponsor_id: query.sponsor_id,
            page: query.page,
            limit: query.limit,
        },
    )
    .await?;

    Ok(ListAccessResponse {
        items: items
            .into_iter()
            .map(|(model, user_disabled_at)| {
                let mut dto = AccessEntryDto::from(model);
                dto.user_disabled_at = user_disabled_at;
                dto
            })
            .collect(),
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
