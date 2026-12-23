use super::*;

#[test]
fn cors_allows_w3c_trace_context_from_browser_requests() {
    let headers = allowed_request_headers();

    assert!(headers.contains(&axum::http::HeaderName::from_static("traceparent")));
}
