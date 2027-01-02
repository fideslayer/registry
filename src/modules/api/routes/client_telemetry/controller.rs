#[path = "contract/contracts.rs"]
/// Provides the strict request schema.
pub(crate) mod contracts;
#[path = "forward.rs"]
/// Turns admitted items into OTLP spans and log records.
mod forward;
#[path = "limits.rs"]
/// Provides the per-caller rate limit and the daily record cap.
mod limits;
#[path = "names.rs"]
/// Provides the fixed lists of accepted names.
mod names;
#[path = "relay.rs"]
/// Holds the limits and the export sink of one instance.
mod relay;

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{rejection::BytesRejection, State},
    http::{header, HeaderMap, StatusCode},
    Extension,
};
pub(crate) use relay::Relay;

use self::contracts::TelemetryBatch;
use crate::modules::api::service::{
    bearer_token, user_management::authenticated_principal, ApiError, DiagnosticAuthState,
    ErrorResponse,
};

/// Maximum JSON body of one telemetry batch, in KiB.
const MAX_BODY_KIB: usize = 16;
/// Maximum JSON body of one telemetry batch.
pub(crate) const MAX_BODY_BYTES: usize = MAX_BODY_KIB * 1024;

/// Relays a bounded batch of browser spans of an authenticated user.
#[utoipa::path(
    post,
    path = "/api/v1/client-telemetry",
    request_body = TelemetryBatch,
    responses(
        (status = 204, description = "Batch accepted"),
        (status = 400, description = "Invalid batch or cookie-bearing request", body = ErrorResponse),
        (status = 401, description = "Bearer authentication failed", body = ErrorResponse),
        (status = 413, description = "Batch body exceeds 16 KiB", body = ErrorResponse),
        (status = 429, description = "Rate limit or daily cap reached; `Retry-After` gives the seconds to wait", body = ErrorResponse)
    ),
    security(("bearerAuth" = []))
)]
pub(crate) async fn ingest_client_telemetry(
    State(state): State<DiagnosticAuthState>,
    Extension(relay): Extension<Arc<Relay>>,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ApiError> {
    // Taken as a result, so a refused body gets the JSON error and a trace code too.
    let body = body.map_err(|rejection| body_error(&rejection))?;
    if headers.contains_key(header::COOKIE) {
        return Err(ApiError::TelemetryCookie);
    }
    // Checked before verification, so one token cannot make repeated Auth Service calls.
    relay.check_rate("token", bearer_token(&headers)?)?;
    let principal = authenticated_principal(&headers, &state.client, &state.settings).await?;
    relay.check_rate("user", &principal.auth0_sub)?;
    let batch = TelemetryBatch::read(&body).inspect_err(|error| {
        tracing::warn!(%error, "client telemetry batch refused");
    })?;
    relay.accept(&batch.spans, &principal.auth0_sub)?;
    Ok(StatusCode::NO_CONTENT)
}

/// The API error of a body that axum did not hand over.
fn body_error(rejection: &BytesRejection) -> ApiError {
    if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::PayloadTooLarge(format!(
            "the telemetry batch is over {MAX_BODY_KIB} KiB. Send fewer spans in one batch."
        ))
    } else {
        ApiError::TelemetryBodyUnread
    }
}
