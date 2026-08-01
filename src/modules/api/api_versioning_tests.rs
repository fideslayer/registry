use crate::modules::api::routes::router::api_version_prefixes;

#[test]
fn api_exposes_legacy_and_v1_prefixes() {
    assert_eq!(api_version_prefixes(), ["/api", "/api/v1"]);
}
