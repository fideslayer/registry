#[path = "contracts.rs"]
/// Provides safe client-auth diagnostic data contracts.
mod contracts;
#[path = "policy.rs"]
/// Provides credential and hostname admission policy.
mod policy;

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
    tracing::warn!(event = "client_auth_diagnostic", auth_provider = "auth0", failure = diagnostic.failure.as_str(), http_status = diagnostic.http_status, auth0_domain = %diagnostic.auth0_domain, "client auth token acquisition failed");
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;
