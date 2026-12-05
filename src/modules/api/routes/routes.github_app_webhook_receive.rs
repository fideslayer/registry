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

/// Receives one GitHub webhook delivery. The signature is checked before anything else.
/// `publish` runs once for a pull request commit that must get a check. The delivery span
/// carries the HTTP route, method and the status of the answer.
pub(crate) fn receive(
    secret: Option<&str>,
    headers: &HeaderMap,
    body: &[u8],
    publish: impl FnOnce(PullTarget, Span),
) -> Response {
    let delivery = header(headers, "x-github-delivery").unwrap_or("-");
    let span = tracing::info_span!(
        "github_webhook_check",
        delivery = %delivery,
        http.route = "/github/webhook",
        http.request.method = "POST",
        http.response.status_code = Empty,
        repository_id = Empty,
        sha = Empty,
        otel.status_code = Empty,
    );
    let status = span.in_scope(|| answer(secret, headers, body, delivery, &span, publish));
    span.record("http.response.status_code", status.as_u16());
    status.into_response()
}

/// Checks the signature and reads the delivery. Returns the status to answer with.
fn answer(
    secret: Option<&str>,
    headers: &HeaderMap,
    body: &[u8],
    delivery: &str,
    span: &Span,
    publish: impl FnOnce(PullTarget, Span),
) -> StatusCode {
    let signature = header(headers, "x-hub-signature-256");
    if let Err(status) = check_signature(secret, signature, body) {
        if status == StatusCode::UNAUTHORIZED {
            tracing::warn!(
                delivery,
                "GitHub webhook rejected: bad or missing signature"
            );
        }
        return status;
    }
    match classify(header(headers, "x-github-event"), delivery, body) {
        Ok(Delivery::Ping) => StatusCode::OK,
        Ok(Delivery::Commit(target)) => {
            span.record("repository_id", target.repository_id.as_str());
            span.record("sha", target.head_sha.as_str());
            publish(target, span.clone());
            StatusCode::ACCEPTED
        }
        Ok(Delivery::Ignore) => StatusCode::ACCEPTED,
        Err(error) => {
            tracing::warn!(delivery = %delivery, %error, "GitHub webhook body is not a valid pull request event");
            StatusCode::BAD_REQUEST
        }
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_receive_tests.rs"]
mod tests;
