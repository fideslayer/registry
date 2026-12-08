use super::AuthorizationDecision;

#[test]
fn decision_with_facts_reads_them() {
    let decision: AuthorizationDecision = serde_json::from_str(
        r#"{"allow":true,"client_id":"web-app","credential_type":"api_token"}"#,
    )
    .expect("decision");
    assert!(decision.allow);
    assert_eq!(decision.client_id.as_deref(), Some("web-app"));
    assert_eq!(decision.credential_type.as_deref(), Some("api_token"));
}

#[test]
fn decision_without_facts_still_parses() {
    let decision: AuthorizationDecision =
        serde_json::from_str(r#"{"allow":false}"#).expect("older decision");
    assert!(!decision.allow);
    assert_eq!(decision.client_id, None);
    assert_eq!(decision.credential_type, None);
}

#[test]
fn bearer_subject_uses_the_user_id_when_auth_service_sends_it() {
    assert_eq!(super::bearer_subject(Some("user-1".to_string())), "user-1");
}

#[test]
fn bearer_subject_is_dash_when_absent_or_empty() {
    assert_eq!(super::bearer_subject(None), "-");
    assert_eq!(super::bearer_subject(Some(String::new())), "-");
}
