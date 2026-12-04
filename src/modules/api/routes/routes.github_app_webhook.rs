use std::sync::{Arc, OnceLock};

use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};

use super::github_app_webhook_signature::check_signature;
use super::routes_settings_environment::env_first;
use crate::modules::api::service::AppState;

/// Route that GitHub posts to. Its authentication is the webhook signature, not a user token.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route("/github/webhook", post(receive))
}

/// Webhook secret from the environment, read once. Blank means the feature is off.
fn webhook_secret() -> Option<&'static str> {
    static SECRET: OnceLock<Option<String>> = OnceLock::new();
    SECRET
        .get_or_init(|| {
            env_first(&["GITHUB_APP_WEBHOOK_SECRET"])
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
        .as_deref()
}

/// Receives one GitHub webhook delivery. The signature is checked before anything else.
async fn receive(headers: HeaderMap, body: Bytes) -> Response {
    let signature = headers
        .get("x-hub-signature-256")
        .and_then(|value| value.to_str().ok());
    if let Err(status) = check_signature(webhook_secret(), signature, &body) {
        return status.into_response();
    }
    let event = headers
        .get("x-github-event")
        .and_then(|value| value.to_str().ok());
    match event {
        Some("ping") => StatusCode::OK.into_response(),
        _ => StatusCode::ACCEPTED.into_response(),
    }
}
