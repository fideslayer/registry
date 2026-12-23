use axum::http::{header, HeaderMap};

use super::{
    reject_credentials, valid_auth0_domain, ClientAuthDiagnostic, ClientAuthFailure,
    MAX_DIAGNOSTIC_BODY_BYTES,
};

#[test]
fn accepts_a_bounded_safe_auth0_failure() {
    let diagnostic: ClientAuthDiagnostic = serde_json::from_str(
        r#"{"failure":"unauthorized_client","auth0Domain":"tenant.us.auth0.com","httpStatus":403}"#,
    )
    .expect("safe diagnostic schema");

    diagnostic.validate().expect("safe diagnostic accepted");
    assert_eq!(diagnostic.failure.as_str(), "unauthorized_client");
    assert_eq!(MAX_DIAGNOSTIC_BODY_BYTES, 1024);
}

#[test]
fn rejects_unknown_token_and_code_fields() {
    for payload in [
        r#"{"failure":"access_denied","auth0Domain":"tenant.us.auth0.com","accessToken":"secret"}"#,
        r#"{"failure":"invalid_grant","auth0Domain":"tenant.us.auth0.com","code":"secret"}"#,
        r#"{"failure":"unknown","auth0Domain":"tenant.us.auth0.com","errorDescription":"secret"}"#,
    ] {
        assert!(
            serde_json::from_str::<ClientAuthDiagnostic>(payload).is_err(),
            "unexpectedly accepted {payload}"
        );
    }
}

#[test]
fn rejects_urls_or_query_strings_in_auth0_domain() {
    for value in [
        "https://tenant.us.auth0.com",
        "tenant.us.auth0.com?code=secret",
        "tenant.us.auth0.com/callback",
        "tenant.us.auth0.com:443",
        "tenant..auth0.com",
    ] {
        assert!(!valid_auth0_domain(value), "unexpectedly accepted {value}");
    }
}

#[test]
fn rejects_credential_bearing_headers() {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        "Bearer secret".parse().expect("header"),
    );
    assert!(reject_credentials(&headers).is_err());

    let mut headers = HeaderMap::new();
    headers.insert(header::COOKIE, "session=secret".parse().expect("header"));
    assert!(reject_credentials(&headers).is_err());
}

#[test]
fn rejects_invalid_status_and_unmapped_failure_values() {
    let diagnostic: ClientAuthDiagnostic = serde_json::from_str(
        r#"{"failure":"access_denied","auth0Domain":"tenant.us.auth0.com","httpStatus":99}"#,
    )
    .expect("schema permits numeric status before semantic validation");
    assert!(diagnostic.validate().is_err());

    assert!(serde_json::from_str::<ClientAuthDiagnostic>(
        r#"{"failure":"server_error","auth0Domain":"tenant.us.auth0.com"}"#,
    )
    .is_err());
}

#[test]
fn allows_network_failure_without_an_http_status() {
    let diagnostic = ClientAuthDiagnostic {
        failure: ClientAuthFailure::NetworkError,
        auth0_domain: "login.example.com".to_string(),
        http_status: None,
        token_purpose: None,
        correlation_id: None,
    };

    diagnostic.validate().expect("network failure accepted");
}
