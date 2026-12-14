#[tokio::test(flavor = "multi_thread")]
async fn mcp_update_system_sets_pr_gate_enforcement_and_reads_it_back() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-mcp-sys-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "mcp-system-update");
    let system_id = "00000000-0000-0000-0000-0000000000a1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Gate".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: false,
        },
    )
    .expect("seed system");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-mcp-sys-1", "workspace-main", now(), "mcp1");
    let args = serde_json::json!({
        "system_id": system_id,
        "name": "Gate",
        "pr_gate_enforcement": true
    });

    let updated = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        &state, &headers, "update_system", &args,
    )
    .await
    .expect("system tool")
    .expect("authorized update");
    assert_eq!(updated["content"][0]["json"]["system"]["pr_gate_enforcement"], true);

    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert!(stored.pr_gate_enforcement);

    let refused = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        &state, &axum::http::HeaderMap::new(), "update_system", &args,
    )
    .await
    .expect("system tool");
    assert!(refused.is_err(), "update without gateway context must fail closed");
    server.abort();
    drop_state(state);
}
