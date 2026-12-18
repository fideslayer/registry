#[test]
fn gateway_principal_facts_are_copied_and_stay_unverified() {
    let principal = super::service::mcp_context::GatewayPrincipal {
        user_id: "user-1".to_string(),
        workspace_id: "workspace-main".to_string(),
        channel: "mcp",
        credential_type: "mcp_oauth",
        client: "client-1".to_string(),
        actor: "unverified",
        subject_name: Some("Dana K.".to_string()),
        client_name: None,
    };
    let origin = WriteOrigin::from_gateway(&principal);
    assert_eq!(origin.channel, "mcp");
    assert_eq!(origin.credential_type, "mcp_oauth");
    assert_eq!(origin.client, "client-1");
    assert_eq!(origin.actor, "unverified");
}
