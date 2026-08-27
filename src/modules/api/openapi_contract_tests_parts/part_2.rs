#[test]
fn swagger_openapi_covers_every_mounted_rest_operation() {
    let document = openapi_document();
    let paths = document
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .expect("OpenAPI document should expose paths");

    for operation in documented_rest_operations() {
        assert!(
            paths.contains_key(&operation.path),
            "missing OpenAPI path {}",
            operation.path
        );
        let path = &paths[&operation.path];
        assert!(
            path.get(operation.method).is_some(),
            "missing OpenAPI operation {} {}",
            operation.method,
            operation.path
        );
    }
}

#[test]
fn cors_allows_w3c_trace_context_from_browser_requests() {
    let headers = allowed_request_headers();

    assert!(headers.contains(&axum::http::HeaderName::from_static("traceparent")));
}

#[test]
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}
