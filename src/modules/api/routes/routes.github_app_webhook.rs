use std::sync::OnceLock;

use axum::{
    extract::Request,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};

use super::github_app_webhook_signature::check_signature;
use super::routes_settings_environment::env_first;

/// GitHub sends deliveries up to 25 MB. Axum's default 2 MB limit would reject larger ones.
const MAX_WEBHOOK_BODY_BYTES: usize = 25 * 1024 * 1024;

/// Route that GitHub posts to. Its authentication is the webhook signature, not a user token.
pub(crate) fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    router_with(webhook_secret())
}

/// The route for a given secret. Split out so tests can pass their own secret.
fn router_with<S>(secret: Option<&'static str>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route(
        "/github/webhook",
        post(move |request: Request| async move { receive_request(secret, request).await }),
    )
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

/// Reads the body only when the feature is on, so a disabled route never reads 25 MB.
async fn receive_request(secret: Option<&'static str>, request: Request) -> Response {
    if secret.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (parts, body) = request.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, MAX_WEBHOOK_BODY_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    receive(secret, &parts.headers, &bytes)
}

/// Receives one GitHub webhook delivery. The signature is checked before anything else.
fn receive(secret: Option<&'static str>, headers: &HeaderMap, body: &[u8]) -> Response {
    let signature = headers
        .get("x-hub-signature-256")
        .and_then(|value| value.to_str().ok());
    if let Err(status) = check_signature(secret, signature, body) {
        if status == StatusCode::UNAUTHORIZED {
            let delivery = headers
                .get("x-github-delivery")
                .and_then(|value| value.to_str().ok())
                .unwrap_or("-");
            tracing::warn!(
                delivery,
                "GitHub webhook rejected: bad or missing signature"
            );
        }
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

#[cfg(test)]
#[path = "routes.github_app_webhook_tests.rs"]
mod tests;
