#[tokio::test(flavor = "multi_thread")]
async fn mcp_list_and_get_systems_use_gateway_view_checks() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-mcp-read-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "mcp-system-read");
    let system_id = "00000000-0000-0000-0000-0000000000d1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Readable".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("seed system");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-mcp-read-1", "workspace-main", now(), "mcpr2");
    let st = &state;
    let hd = &headers;

    let listed = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "list_systems",
        &serde_json::json!({ "workspace_id": "workspace-main" }),
    )
    .await
    .expect("system tool")
    .expect("authorized list");
    let systems = listed["content"][0]["json"]["systems"].as_array().expect("systems array");
    assert!(systems.iter().any(|system| system["id"] == system_id));

    let read = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "get_system",
        &serde_json::json!({ "system_id": system_id }),
    )
    .await
    .expect("system tool")
    .expect("authorized get");
    assert_eq!(read["content"][0]["json"]["system"]["name"], "Readable");

    let anonymous = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        &axum::http::HeaderMap::new(),
        "get_system",
        &serde_json::json!({ "system_id": system_id }),
    )
    .await
    .expect("system tool");
    assert!(anonymous.is_err(), "get without gateway context fails closed");
    server.abort();
    drop_state(state);
}
