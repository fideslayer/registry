use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Serialize;
use serde_json::Value;

use super::UserManagementSettings;

pub(crate) const TEST_ISSUER: &str = "https://fideslayer-test.auth0.com/";
pub(crate) const TEST_AUDIENCE: &str = "fideslayer-api";
const TEST_KID: &str = "fideslayer-test-key";
const TEST_SECRET: &[u8] = b"fideslayer-test-secret-with-enough-entropy";
const TEST_JWKS: &str = r#"{
  "keys": [
    {
      "kty": "oct",
      "kid": "fideslayer-test-key",
      "alg": "HS256",
      "k": "ZmlkZXNsYXllci10ZXN0LXNlY3JldC13aXRoLWVub3VnaC1lbnRyb3B5"
    }
  ]
}"#;

#[derive(Serialize)]
struct TestClaims {
    sub: String,
    aud: String,
    iss: String,
    exp: i64,
    email: String,
    email_verified: bool,
    #[serde(rename = "https://fideslayer.com/workspace_ids")]
    workspace_ids: Vec<String>,
}

pub(crate) fn auth_headers(token: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        "authorization",
        format!("Bearer {token}")
            .parse()
            .expect("authorization header"),
    );
    headers
}

pub(crate) fn auth_test_settings() -> UserManagementSettings {
    UserManagementSettings {
        issuer: TEST_ISSUER.to_string(),
        audience: TEST_AUDIENCE.to_string(),
        jwks_url: "https://fideslayer-test.auth0.com/.well-known/jwks.json".to_string(),
        jwks_json: Some(TEST_JWKS.to_string()),
        algorithm: "HS256".to_string(),
    }
}

pub(crate) fn test_jwt(sub: &str, audience: &str, lifetime_seconds: i64) -> String {
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(TEST_KID.to_string());
    encode(
        &header,
        &TestClaims {
            sub: sub.to_string(),
            aud: audience.to_string(),
            iss: TEST_ISSUER.to_string(),
            exp: (Utc::now() + Duration::seconds(lifetime_seconds)).timestamp(),
            email: "ofek@example.com".to_string(),
            email_verified: true,
            workspace_ids: vec!["workspace-main".to_string()],
        },
        &EncodingKey::from_secret(TEST_SECRET),
    )
    .expect("test jwt signed")
}

pub(crate) fn test_jwt_from_claims(mut claims: Value) -> String {
    claims["exp"] = Value::from((Utc::now() + Duration::seconds(300)).timestamp());
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(TEST_KID.to_string());
    encode(&header, &claims, &EncodingKey::from_secret(TEST_SECRET)).expect("test jwt signed")
}
