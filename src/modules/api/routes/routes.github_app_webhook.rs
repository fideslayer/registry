use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Router,
};

use super::github_app_webhook_publish::publish_target;
use super::github_app_webhook_receive::receive;
use crate::modules::api::service::AppState;

/// GitHub sends deliveries up to 25 MB. Axum's default 2 MB limit would reject larger ones.
const MAX_WEBHOOK_BODY_BYTES: usize = 25 * 1024 * 1024;

/// Route that GitHub posts to. Its authentication is the webhook signature, not a user token.
/// The secret comes from the application state, read once at startup.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new().route(
        "/github/webhook",
        post(
            move |State(state): State<Arc<AppState>>, request: Request| async move {
                let secret = state.webhook_secret.clone();
                receive_request(secret.as_deref(), Some(&state), request).await
            },
        ),
    )
}

/// The route for a given secret, with no publishing. Tests use it to check the HTTP answers.
#[cfg(test)]
fn router_with<S>(secret: Option<&'static str>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route(
        "/github/webhook",
        post(move |request: Request| async move { receive_request(secret, None, request).await }),
    )
}

/// Reads the body only when the feature is on, so a disabled route never reads 25 MB.
async fn receive_request(
    secret: Option<&str>,
    state: Option<&Arc<AppState>>,
    request: Request,
) -> Response {
    if secret.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (parts, body) = request.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, MAX_WEBHOOK_BODY_BYTES).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    receive(secret, &parts.headers, &bytes, |target, span| {
        if let Some(state) = state {
            publish_target(state, target, span);
        }
    })
}

/// The route for a given secret, with no publishing. Tests use it to check the HTTP answers.
#[cfg(test)]
#[path = "routes.github_app_webhook_tests.rs"]
mod tests;
