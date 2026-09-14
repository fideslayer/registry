use super::ClientAuthDiagnostic;

#[test]
fn accepts_optional_purpose_and_uuid_but_never_arbitrary_identity_or_secrets() {
    let base = serde_json::json!({
        "failure": "consent_required", "auth0Domain": "tenant.example.test",
        "tokenPurpose": "assistant", "correlationId": "a66d5552-13c1-4e76-aaf9-74cc1d457451"
    });
    let diagnostic: ClientAuthDiagnostic = serde_json::from_value(base.clone()).expect("safe event");
    diagnostic.validate().expect("valid correlation");
    for (field, value) in [
        ("tokenPurpose", "arbitrary audience"), ("correlationId", "provider secret"),
        ("userId", "spoofed-user"), ("email", "person@example.test"),
        ("cookie", "secret"), ("otp", "123456"), ("accessToken", "secret"),
    ] {
        let mut payload = base.clone();
        payload[field] = serde_json::json!(value);
        assert!(serde_json::from_value::<ClientAuthDiagnostic>(payload).is_err());
    }
}

#[test]
fn openapi_declares_authentication_only_for_the_attribution_route() {
    let document = crate::modules::api::routes::openapi::openapi_document();
    assert_eq!(document["components"]["securitySchemes"]["bearerAuth"]["scheme"], "bearer");
    assert_eq!(document["paths"]["/api/v1/client-auth/diagnostics/attributed"]["post"]["security"], serde_json::json!([{"bearerAuth": []}]));
    assert!(document["paths"]["/api/v1/client-auth/diagnostics"]["post"].get("security").is_none());
}
