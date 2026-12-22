use super::AuthenticatedPrincipal;

#[test]
fn verify_response_without_fact_fields_still_parses() {
    let json = r#"{"user_id":"u1","auth0_sub":"auth0|u1","email":null,
        "email_verified":true,"workspace_ids":[]}"#;
    let principal: AuthenticatedPrincipal = serde_json::from_str(json).expect("older shape");
    assert_eq!(principal.client_id, None);
    assert_eq!(principal.credential_type, None);
}

#[test]
fn verify_response_with_fact_fields_is_read() {
    let json = r#"{"user_id":"u1","auth0_sub":"auth0|u1","email":null,
        "email_verified":true,"workspace_ids":[],
        "client_id":"web-client","credential_type":"session"}"#;
    let principal: AuthenticatedPrincipal = serde_json::from_str(json).expect("new shape");
    assert_eq!(principal.client_id.as_deref(), Some("web-client"));
    assert_eq!(principal.credential_type.as_deref(), Some("session"));
}
