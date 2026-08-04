use crate::modules::api::{
    routes::router::api_version_prefixes, service::parse_cors_allowed_origins_for_test,
};

#[test]
fn api_exposes_legacy_and_v1_prefixes() {
    assert_eq!(api_version_prefixes(), ["/api", "/api/v1"]);
}

#[test]
fn api_exposes_canonical_validation_routes_with_release_check_aliases() {
    let router_source = include_str!("routes/router.rs");

    assert!(router_source.contains("/validations"));
    assert!(router_source.contains("/validations/start"));
    assert!(router_source.contains("/release-checks"));
    assert!(router_source.contains("/runs/start"));
}

#[test]
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}
