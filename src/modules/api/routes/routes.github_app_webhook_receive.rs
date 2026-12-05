use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use tracing::{field::Empty, Span};

use super::github_app_webhook_delivery::{classify, Delivery, PullTarget};
use super::github_app_webhook_signature::check_signature;

/// Reads one header as text, if it is present and valid.
fn header<'headers>(headers: &'headers HeaderMap, name: &str) -> Option<&'headers str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Receives one GitHub webhook delivery. The signature is checked before anything else, so an
/// unsigned request opens no span of its own. `publish` runs once for a pull request commit that
/// must get a check. The delivery span is a child of the HTTP request span, which carries the
/// route, method and status, and ends with the answer. The background publish gets its own root
/// span, linked to the delivery span.
pub(crate) fn receive(
    secret: Option<&str>,
    headers: &HeaderMap,
    body: &[u8],
    publish: impl FnOnce(PullTarget, Span),
) -> Response {
    let signature = header(headers, "x-hub-signature-256");
    if let Err(status) = check_signature(secret, signature, body) {
        if status == StatusCode::UNAUTHORIZED {
            tracing::warn!("GitHub webhook rejected: bad or missing signature");
        }
        return status.into_response();
    }
    let delivery = header(headers, "x-github-delivery").unwrap_or("-");
    let span = tracing::info_span!(
        "github_webhook_check",
        delivery = %delivery,
        repository_id = Empty,
        sha = Empty,
    );
    span.in_scope(|| answer(headers, body, delivery, &span, publish))
        .into_response()
}

/// Reads a signed delivery. Returns the status to answer with.
fn answer(
    headers: &HeaderMap,
    body: &[u8],
    delivery: &str,
    span: &Span,
    publish: impl FnOnce(PullTarget, Span),
) -> StatusCode {
    match classify(header(headers, "x-github-event"), delivery, body) {
        Ok(Delivery::Ping) => StatusCode::OK,
        Ok(Delivery::Commit(target)) => {
            span.record("repository_id", target.repository_id.as_str());
            span.record("sha", target.head_sha.as_str());
            let publish_span = tracing::info_span!(
                parent: None,
                "github_webhook_publish",
                delivery = %delivery,
                repository_id = %target.repository_id,
                sha = %target.head_sha,
                otel.status_code = Empty,
            );
            publish_span.follows_from(span);
            publish(target, publish_span);
            StatusCode::ACCEPTED
        }
        Ok(Delivery::Ignore) => StatusCode::ACCEPTED,
        Err(error) => {
            tracing::warn!(%error, "GitHub webhook body is not a valid pull request event");
            StatusCode::BAD_REQUEST
        }
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_receive_tests.rs"]
mod tests;
