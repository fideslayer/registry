use std::time::Duration;

use axum::http::StatusCode;

use super::ApiError;

/// Longest the key check may take.
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// Auth Service answers 401 both for a refused caller and for a wrong service key. This asks an
/// endpoint that needs only the key, so a wrong key is never blamed on the caller.
pub(crate) async fn refused_credential(
    client: &reqwest::Client,
    auth_service_url: &str,
    service_key: &str,
) -> ApiError {
    let mut trace_headers = axum::http::HeaderMap::new();
    crate::telemetry::inject_current_context(&mut trace_headers);
    let probe = client
        .post(format!("{auth_service_url}/v1/service/workspaces/existence"))
        .header("X-Auth-Service-Key", service_key)
        .headers(trace_headers)
        .timeout(PROBE_TIMEOUT)
        // Empty on purpose: a right key answers 400 without reading any data.
        .json(&serde_json::json!({ "workspace_ids": [] }))
        .send()
        .await;
    match probe {
        Ok(response) if response.status() == StatusCode::UNAUTHORIZED => {
            ApiError::ServiceKeyRejected
        }
        Ok(_) => ApiError::Unauthorized,
        Err(error) => {
            tracing::warn!(%error, "Auth Service key check failed");
            ApiError::Unauthorized
        }
    }
}

/// Returns the `error` text that Auth Service wrote for the caller. Any other body is logged and
/// replaced, so raw upstream text never reaches a client.
pub(crate) async fn upstream_message(response: reqwest::Response) -> Result<String, ApiError> {
    let status = response.status();
    let text = response.text().await?;
    let authored = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|body| body.get("error")?.as_str().map(str::to_string));
    Ok(authored.map_or_else(
        || {
            let body: String = text.chars().take(200).collect();
            tracing::warn!(%status, %body, "Auth Service refusal had no error text");
            "the sign-in service refused this change. Check the values, then try again".to_string()
        },
        |message| {
            let message = message.trim_start_matches("bad request: ");
            message.trim_start_matches("conflict: ").to_string()
        },
    ))
}
