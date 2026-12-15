
#[tokio::test(flavor = "multi_thread")]
async fn mcp_environment_settings_read_back_after_update() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-mcp-env-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "mcp-environment-settings");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-mcp-env-1", "workspace-main", now(), "mcpe1");
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-0000000000c1".to_string(),
            name: "Gate".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("seed system");
    let st = &state;
    let hd = &headers;
    let saved = crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "update_environment_settings",
        &serde_json::json!({
            "workspace_id": "workspace-main",
            "environments": [{
                "reference": { "system_id": "00000000-0000-0000-0000-0000000000c1", "key": "prod" },
                "system_name": "Gate",
                "prompt": "Use the production target."
            }]
        }),
    )
    .await
    .expect("settings tool")
    .expect("authorized update");
    assert!(saved["content"][0]["json"]["settings"]["environments"].is_array());

    let read = crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "get_environment_settings",
        &serde_json::json!({ "workspace_id": "workspace-main" }),
    )
    .await
    .expect("settings tool")
    .expect("authorized read");
    assert!(read["content"][0]["json"]["settings"]["environments"].is_array());
    assert!(read["content"][0]["json"]["settings"]["environments"]
        .to_string()
        .contains("\"prod\""));

    let missing = crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "update_environment_settings",
        &serde_json::json!({ "workspace_id": "workspace-main" }),
    )
    .await
    .expect("settings tool");
    assert!(missing.is_err(), "an update without environments must be refused");
    server.abort();
    drop_state(state);
}
