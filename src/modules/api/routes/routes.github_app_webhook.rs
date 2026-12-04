use std::sync::{Arc, OnceLock};

use axum::{
    body::Bytes,
    extract::DefaultBodyLimit,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};

use super::github_app_webhook_signature::check_signature;
use super::routes_settings_environment::env_first;
use crate::modules::api::service::AppState;

/// GitHub sends deliveries up to 25 MB. Axum's default 2 MB limit would reject larger ones.
const MAX_WEBHOOK_BODY_BYTES: usize = 25 * 1024 * 1024;

/// Route that GitHub posts to. Its authentication is the webhook signature, not a user token.
pub(crate) fn router() -> Router<Arc<AppState>> {
    router_with(webhook_secret())
}

/// The route for a given secret. Split out so tests can pass their own secret.
fn router_with<S>(secret: Option<&'static str>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/github/webhook",
            post(move |headers: HeaderMap, body: Bytes| {
                std::future::ready(receive(secret, &headers, &body))
            }),
        )
        .layer(DefaultBodyLimit::max(MAX_WEBHOOK_BODY_BYTES))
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
