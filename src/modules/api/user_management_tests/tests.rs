use super::*;
use axum::http::HeaderMap;
#[test]
fn bearer_token_extraction_requires_authorization_header() {
    let headers = HeaderMap::new();
    assert!(matches!(
        bearer_token_for_test(&headers).expect_err("missing bearer denied"),
        ApiError::CredentialMissing
    ));
}
#[test]
fn user_management_settings_require_auth_service_configuration() {
    let missing_url = UserManagementSettings {
        auth_service_url: String::new(),
        auth_service_api_key: "registry-secret".to_string(),
    };
    assert!(matches!(
        missing_url
            .validate_for_startup()
            .expect_err("missing Auth Service URL fails fast"),
        ApiError::Configuration(message) if message == "AUTH_SERVICE_URL is required"
    ));
    let missing_key = UserManagementSettings {
        auth_service_url: "http://auth-service:8788".to_string(),
        auth_service_api_key: String::new(),
    };
    assert!(matches!(
        missing_key
            .validate_for_startup()
            .expect_err("missing Auth Service key fails fast"),
        ApiError::Configuration(message) if message == "AUTH_SERVICE_API_KEY is required"
    ));
}
#[tokio::test]
async fn auth_service_verification_forwards_bearer_and_service_key_and_returns_trusted_principal() {
    use axum::{
        http::{header, StatusCode},
        routing::post,
        Json, Router,
    };
    async fn verify(headers: HeaderMap) -> Result<Json<serde_json::Value>, StatusCode> {
        if headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            != Some("Bearer access-token")
            || headers
                .get("x-auth-service-key")
                .and_then(|value| value.to_str().ok())
                != Some("registry-secret")
        {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Json(serde_json::json!({
            "user_id": "user-123",
            "auth0_sub": "auth0|ofek",
            "email": "ofek@example.com",
            "email_verified": true,
            "workspace_ids": ["workspace-main"]
        })))
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("mock Auth Service listener");
    let address = listener.local_addr().expect("mock Auth Service address");
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v1/verify", post(verify)))
            .await
            .expect("mock Auth Service serves");
    });
    let mut settings = auth_test_support::auth_test_settings();
    settings.auth_service_url = format!("http://{address}");
    let headers = auth_test_support::auth_headers("access-token");
    let client = reqwest::Client::new();
    let principal = authenticated_principal_for_test(&headers, &client, &settings)
        .await
        .expect("Auth Service verified principal");
    server.abort();
    assert_eq!(principal.user_id, "user-123");
    assert_eq!(principal.auth0_sub, "auth0|ofek");
    assert_eq!(principal.email.as_deref(), Some("ofek@example.com"));
    assert!(principal.email_verified);
    assert_eq!(principal.workspace_ids, vec!["workspace-main".to_string()]);
}
#[test]
fn an_empty_bearer_token_is_a_missing_sign_in() {
    let mut headers = HeaderMap::new();
    headers.insert("authorization", "Bearer ".parse().expect("header"));
    let error = bearer_token_for_test(&headers).expect_err("empty token");
    assert!(matches!(error, ApiError::CredentialMissing));
}
