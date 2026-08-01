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
