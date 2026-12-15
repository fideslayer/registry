use axum::http::HeaderMap;

use crate::modules::api::service::{
    user_management::{authenticated_principal, AuthenticatedPrincipal}, AppState, ApiError,
};

/// Resolves the authenticated principal for a System-member operation.
pub(super) async fn authenticated_member_principal(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<AuthenticatedPrincipal, ApiError> {
    authenticated_principal(headers, &state.client, &state.settings.user_management).await
}
