/// Builds a browser-session gateway principal for MCP read-authorization tests.
fn gateway_principal(user_id: &str, workspace_id: &str) -> GatewayPrincipal {
    GatewayPrincipal {
        user_id: user_id.to_string(),
        workspace_id: workspace_id.to_string(),
        channel: "ui",
        credential_type: "session",
        client: "-".to_string(),
        actor: "unverified",
        subject_name: None,
        client_name: None,
    }
}
