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
/// carries the HTTP route, method and the status of the answer, and ends with the answer. The
/// background publish gets its own root span, linked to the delivery span. The sender-controlled
/// delivery id is recorded only after the signature verifies.
pub(crate) fn receive(
    secret: Option<&str>,
    headers: &HeaderMap,
    body: &[u8],
    publish: impl FnOnce(PullTarget, Span),
) -> Response {
    let delivery = header(headers, "x-github-delivery").unwrap_or("-");
    let span = tracing::info_span!(
        "github_webhook_check",
        delivery = Empty,
        http.route = "/github/webhook",
        http.request.method = "POST",
        http.response.status_code = Empty,
        repository_id = Empty,
        sha = Empty,
    );
    let status = span.in_scope(|| answer(secret, headers, body, delivery, &span, publish));
    // i64: tracing-opentelemetry exports unsigned fields as strings, breaking numeric TraceQL.
    span.record("http.response.status_code", i64::from(status.as_u16()));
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
            tracing::warn!("GitHub webhook rejected: bad or missing signature");
        }
        return status;
    }
    span.record("delivery", delivery);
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
            tracing::warn!(delivery = %delivery, %error, "GitHub webhook body is not a valid pull request event");
            StatusCode::BAD_REQUEST
        }
    }
}

#[cfg(test)]
#[path = "routes.github_app_webhook_receive_tests.rs"]
mod tests;
