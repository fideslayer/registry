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
