use std::sync::{Arc, OnceLock};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Router,
};

use super::github_app_webhook_delivery::{classify, Delivery, PullTarget};
use super::github_app_webhook_publish::publish_target;
use super::github_app_webhook_signature::check_signature;
use super::routes_settings_environment::env_first;
use crate::modules::api::service::AppState;

/// GitHub sends deliveries up to 25 MB. Axum's default 2 MB limit would reject larger ones.
const MAX_WEBHOOK_BODY_BYTES: usize = 25 * 1024 * 1024;

/// Route that GitHub posts to. Its authentication is the webhook signature, not a user token.
pub(crate) fn router() -> Router<Arc<AppState>> {
    let secret = webhook_secret();
    Router::new().route(
        "/github/webhook",
        post(
            move |State(state): State<Arc<AppState>>, request: Request| async move {
                receive_request(secret, Some(&state), request).await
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

/// Reads one header as text, if it is present and valid.
fn header<'headers>(headers: &'headers HeaderMap, name: &str) -> Option<&'headers str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Reads the body only when the feature is on, so a disabled route never reads 25 MB.
async fn receive_request(
    secret: Option<&'static str>,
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

/// Receives one GitHub webhook delivery. The signature is checked before anything else.
/// `publish` runs once for a pull request commit that must get a check.
fn receive(
    secret: Option<&'static str>,
    headers: &HeaderMap,
    body: &[u8],
    publish: impl FnOnce(PullTarget, tracing::Span),
) -> Response {
    let signature = header(headers, "x-hub-signature-256");
    if let Err(status) = check_signature(secret, signature, body) {
        if status == StatusCode::UNAUTHORIZED {
            let delivery = header(headers, "x-github-delivery").unwrap_or("-");
            tracing::warn!(
                delivery,
                "GitHub webhook rejected: bad or missing signature"
            );
        }
        return status.into_response();
    }
    let delivery = header(headers, "x-github-delivery").unwrap_or("-");
    match classify(header(headers, "x-github-event"), delivery, body) {
        Ok(Delivery::Ping) => StatusCode::OK.into_response(),
        Ok(Delivery::Commit(target)) => {
            let span = tracing::info_span!(
                "github_webhook_check",
                delivery = %delivery,
                repository_id = %target.repository_id,
                sha = %target.head_sha,
            );
            publish(target, span);
            StatusCode::ACCEPTED.into_response()
        }
        Ok(Delivery::Ignore) => StatusCode::ACCEPTED.into_response(),
        Err(error) => {
            tracing::warn!(delivery = %delivery, %error, "GitHub webhook body is not a valid pull request event");
            StatusCode::BAD_REQUEST.into_response()
        }
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_tests.rs"]
mod tests;
