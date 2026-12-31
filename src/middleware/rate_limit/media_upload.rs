//! Per-user rate-limit middleware for `POST /api/v1/media/{images,videos}`.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::auth::AuthContext;
use crate::middleware::rate_limit::enforce_user_rate_limit;
use crate::state::AppState;
use crate::utils::rate_limit::RateLimitTier;

/// Applies [`RateLimitTier::MediaUpload`] keyed strictly by `auth.user.id`.
pub async fn rate_limit_media_upload(
    State(state): State<AppState>,
    auth: AuthContext,
    req: Request,
    next: Next,
) -> Response {
    enforce_user_rate_limit(state, auth, RateLimitTier::MediaUpload, req, next).await
}
