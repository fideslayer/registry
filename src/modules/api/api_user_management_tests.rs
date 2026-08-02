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
fn user_management_settings_require_production_auth0_config() {
    let missing_issuer = UserManagementSettings {
        issuer: String::new(),
        audience: auth_test_support::TEST_AUDIENCE.to_string(),
        jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
        jwks_json: None,
        algorithm: "RS256".to_string(),
    };
    assert!(matches!(
        missing_issuer
            .validate_for_startup()
            .expect_err("missing issuer fails fast"),
        ApiError::Configuration(message) if message == "AUTH0_ISSUER is required"
    ));

    let missing_jwks = UserManagementSettings {
        issuer: auth_test_support::TEST_ISSUER.to_string(),
        audience: auth_test_support::TEST_AUDIENCE.to_string(),
        jwks_url: String::new(),
        jwks_json: None,
        algorithm: "RS256".to_string(),
    };
    assert!(matches!(
        missing_jwks
            .validate_for_startup()
            .expect_err("missing jwks url fails fast"),
        ApiError::Configuration(message) if message == "AUTH0_JWKS_URL is required"
    ));

    let hs256_without_inline_jwks = UserManagementSettings {
        issuer: auth_test_support::TEST_ISSUER.to_string(),
        audience: auth_test_support::TEST_AUDIENCE.to_string(),
        jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
        jwks_json: None,
        algorithm: "HS256".to_string(),
    };
    assert!(matches!(
        hs256_without_inline_jwks
            .validate_for_startup()
            .expect_err("symmetric auth disabled in production"),
        ApiError::Configuration(message) if message == "AUTH0_JWT_ALGORITHM must be RS256 outside inline JWKS tests"
    ));
}

#[tokio::test]
async fn auth0_jwt_derives_principal_from_verified_token() {
    let settings = auth_test_support::auth_test_settings();
    let client = reqwest::Client::new();
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!(
            "Bearer {}",
            auth_test_support::test_jwt("auth0|ofek", auth_test_support::TEST_AUDIENCE, 300)
        )
        .parse()
        .expect("authorization header"),
    );
    headers.insert(
        "x-fideslayer-user-id",
        "attacker".parse().expect("spoofed legacy header"),
    );

    let principal = authenticated_principal_for_test(&headers, &client, &settings)
        .await
        .expect("jwt verified");

    assert_eq!(principal.auth0_sub, "auth0|ofek");
    assert_eq!(principal.user_id, "auth0|ofek");
    assert_eq!(principal.email.as_deref(), Some("ofek@example.com"));
    assert!(principal.email_verified);
    assert_eq!(principal.workspace_ids, vec!["workspace-main".to_string()]);
}

#[tokio::test]
async fn auth0_jwt_requires_registered_claims() {
    let settings = auth_test_support::auth_test_settings();
    let client = reqwest::Client::new();
    let missing_audience = auth_test_support::auth_headers(
        &auth_test_support::test_jwt_from_claims(serde_json::json!({
            "sub": "auth0|ofek",
            "iss": auth_test_support::TEST_ISSUER,
            "email": "ofek@example.com",
            "email_verified": true,
            "https://fideslayer.com/workspace_ids": ["workspace-main"]
        })),
    );

    assert!(matches!(
        authenticated_principal_for_test(&missing_audience, &client, &settings)
            .await
            .expect_err("missing audience denied"),
        ApiError::Unauthorized
    ));
}

#[tokio::test]
async fn auth0_jwt_rejects_wrong_audience_and_expired_tokens() {
    let settings = auth_test_support::auth_test_settings();
    let client = reqwest::Client::new();
    let wrong_audience = auth_test_support::auth_headers(&auth_test_support::test_jwt(
        "auth0|ofek",
        "other-api",
        300,
    ));
    let expired = auth_test_support::auth_headers(&auth_test_support::test_jwt(
        "auth0|ofek",
        auth_test_support::TEST_AUDIENCE,
        -300,
    ));

    assert!(matches!(
        authenticated_principal_for_test(&wrong_audience, &client, &settings)
            .await
            .expect_err("wrong audience denied"),
        ApiError::Unauthorized
    ));
    assert!(matches!(
        authenticated_principal_for_test(&expired, &client, &settings)
            .await
            .expect_err("expired denied"),
        ApiError::Unauthorized
    ));
}
