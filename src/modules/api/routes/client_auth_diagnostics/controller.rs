#[path = "contracts.rs"]
/// Provides safe client-auth diagnostic data contracts.
mod contracts;
#[path = "policy.rs"]
/// Provides credential and hostname admission policy.
mod policy;

#[path = "attribution.rs"]
/// Verifies the principal for separately authenticated diagnostic reports.
pub(crate) mod attribution;
pub(crate) use attribution::{ingest_attributed_client_auth_diagnostic, DiagnosticAuthState};

use axum::{
    http::{HeaderMap, StatusCode},
    Json,
};

use self::policy::reject_credentials;
use crate::modules::api::service::ApiError;

pub(crate) use self::contracts::{ClientAuthDiagnostic, MAX_DIAGNOSTIC_BODY_BYTES};
#[cfg(test)]
pub(crate) use self::contracts::ClientAuthFailure;
#[cfg(test)]
use self::policy::valid_auth0_domain;

/// Records a deliberately narrow, credential-free Auth0 token-acquisition failure.
#[utoipa::path(
    post,
    path = "/api/v1/client-auth/diagnostics",
    request_body = ClientAuthDiagnostic,
    responses(
        (status = 204, description = "Diagnostic accepted"),
        (status = 400, description = "Invalid or credential-bearing diagnostic"),
        (status = 413, description = "Diagnostic body exceeds 1 KiB")
    )
)]
pub(crate) async fn ingest_client_auth_diagnostic(
    headers: HeaderMap,
    Json(diagnostic): Json<ClientAuthDiagnostic>,
) -> Result<StatusCode, ApiError> {
    reject_credentials(&headers)?;
    diagnostic.validate()?;
    record_diagnostic(&diagnostic, None);
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "tests/controller.rs"]
mod tests;

/// Logs only allowlisted client fields and optional server-verified internal identity.
fn record_diagnostic(diagnostic: &ClientAuthDiagnostic, user_id: Option<&str>) {
    tracing::warn!(
        event = "client_auth_diagnostic", auth_provider = "auth0",
        source = "untrusted_client_report", identity_verified = user_id.is_some(),
        user_id, failure = diagnostic.failure.as_str(),
        http_status = diagnostic.http_status, auth0_domain = %diagnostic.auth0_domain,
        token_purpose = diagnostic.token_purpose.as_ref().map(contracts::TokenPurpose::as_str),
        correlation_id = diagnostic.correlation_id.map(|id| id.to_string()),
        "client auth token acquisition failed"
    );
}

#[cfg(test)]
#[path = "tests/correlation.rs"]
mod correlation_tests;
