use super::*;

use axum::http::HeaderMap;

#[test]
fn bearer_token_extraction_requires_authorization_header() {
    let headers = HeaderMap::new();

    assert!(matches!(
        bearer_token_for_test(&headers).expect_err("missing bearer denied"),
        ApiError::Unauthorized
    ));
}

#[test]
fn bearer_token_extraction_rejects_malformed_headers() {
    for value in ["Basic abc", "Bearer", "Bearer "] {
        let mut headers = HeaderMap::new();
        headers.insert(
            "authorization",
            value.parse().expect("authorization header"),
        );
        assert!(matches!(
            bearer_token_for_test(&headers).expect_err("malformed bearer denied"),
            ApiError::Unauthorized
        ));
    }
}

#[test]
fn auth_service_settings_require_private_endpoint_and_key() {
    let missing_endpoint = UserManagementSettings {
        auth_service_base_url: String::new(),
        auth_service_api_key: "test-key".to_string(),
    };
    assert!(matches!(
        missing_endpoint
            .validate_for_startup()
            .expect_err("missing auth service endpoint fails fast"),
        ApiError::Configuration(message) if message == "AUTH_SERVICE_BASE_URL is required"
    ));

    let missing_key = UserManagementSettings {
        auth_service_base_url: "http://auth-service:8788".to_string(),
        auth_service_api_key: String::new(),
    };
    assert!(matches!(
        missing_key
            .validate_for_startup()
            .expect_err("missing auth service key fails fast"),
        ApiError::Configuration(message) if message == "AUTH_SERVICE_API_KEY is required"
    ));
}
