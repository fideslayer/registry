use std::sync::Arc;
use axum::{extract::{FromRef, State}, http::{header, HeaderMap, StatusCode}, Json};
use crate::modules::api::{service::{ApiError, AppState, UserManagementSettings, user_management::authenticated_principal}};
use super::{record_diagnostic, ClientAuthDiagnostic};

/// Minimal authentication state; attribution does not access product storage.
#[derive(Clone)]
pub(crate) struct DiagnosticAuthState {
    /// Client used for trusted Auth Service verification.
    pub(crate) client: reqwest::Client,
    /// Server-owned Auth Service endpoint and credential.
    pub(crate) settings: UserManagementSettings,
}

impl FromRef<Arc<AppState>> for DiagnosticAuthState {
    fn from_ref(input: &Arc<AppState>) -> Self {
        Self { client: input.client.clone(), settings: input.settings.user_management.clone() }
    }
}

/// Attributes an untrusted browser report only to an Auth Service verified principal.
#[utoipa::path(
    post,
    path = "/api/v1/client-auth/diagnostics/attributed",
    request_body = ClientAuthDiagnostic,
    responses(
        (status = 204, description = "Attributed diagnostic accepted"),
        (status = 400, description = "Invalid diagnostic or cookie-bearing request"),
        (status = 401, description = "Bearer authentication failed"),
        (status = 413, description = "Diagnostic body exceeds 1 KiB")
    ),
    security(("bearerAuth" = []))
)]
pub(crate) async fn ingest_attributed_client_auth_diagnostic(
    State(state): State<DiagnosticAuthState>,
    headers: HeaderMap,
    Json(diagnostic): Json<ClientAuthDiagnostic>,
) -> Result<StatusCode, ApiError> {
    if headers.contains_key(header::COOKIE) {
        return Err(ApiError::BadRequest("client-auth diagnostics must not include cookies".to_string()));
    }
    diagnostic.validate()?;
    let principal = authenticated_principal(&headers, &state.client, &state.settings).await?;
    record_diagnostic(&diagnostic, Some(&principal.user_id));
    Ok(StatusCode::NO_CONTENT)
}
