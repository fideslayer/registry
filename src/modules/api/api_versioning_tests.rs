use crate::modules::api::{
    routes::{
        openapi::{documented_rest_operations, openapi_document},
        router::api_version_prefixes,
    },
    service::parse_cors_allowed_origins_for_test,
};

#[test]
fn api_exposes_legacy_and_v1_prefixes() {
    assert_eq!(api_version_prefixes(), ["/api", "/api/v1"]);
}

#[test]
fn api_exposes_canonical_validation_routes_with_release_check_aliases() {
    let routes = api_version_prefixes().map(|prefix| format!("{prefix}/validations"));
    assert_eq!(routes, ["/api/validations", "/api/v1/validations"]);

    let aliases = api_version_prefixes().map(|prefix| format!("{prefix}/release-checks"));
    assert_eq!(aliases, ["/api/release-checks", "/api/v1/release-checks"]);
}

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
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}
