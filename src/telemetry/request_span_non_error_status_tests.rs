use opentelemetry::trace::Status;

use super::request_span_tests::{attribute, exported_request_span};

#[tokio::test]
async fn success_leaves_the_span_status_unset() {
    let span = exported_request_span("/ok").await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(
        attribute(&span, "http.response.status_code").as_deref(),
        Some("200")
    );
}

#[tokio::test]
async fn client_error_is_not_a_span_error() {
    let span = exported_request_span("/missing").await;
    assert_eq!(span.status, Status::Unset);
    assert_eq!(
        attribute(&span, "http.response.status_code").as_deref(),
        Some("404")
    );
}
