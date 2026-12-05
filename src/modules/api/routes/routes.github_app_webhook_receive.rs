use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};

use super::github_app_webhook_delivery::{classify, Delivery, PullTarget};
use super::github_app_webhook_signature::check_signature;

/// Reads one header as text, if it is present and valid.
fn header<'headers>(headers: &'headers HeaderMap, name: &str) -> Option<&'headers str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Receives one GitHub webhook delivery. The signature is checked before anything else.
/// `publish` runs once for a pull request commit that must get a check.
pub(crate) fn receive(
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
                otel.status_code = tracing::field::Empty,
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
