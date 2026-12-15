#[tokio::test(flavor = "multi_thread")]
async fn mcp_records_and_reads_a_not_applicable_reason() {
    let routes = service_action_route("gw-owner-pv", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "mcp-not-applicable");
    let system_id = "00000000-0000-0000-0000-0000000000e1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Validated".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("seed system");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-owner-pv", "workspace-main", now(), "mcppv1");
    let st = &state;
    let hd = &headers;
    let sha = "1111111111111111111111111111111111111111";
    crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "put_not_applicable_setting",
        &serde_json::json!({ "workspace_id": "workspace-main", "allow_not_applicable_validation": true }),
    )
    .await
    .expect("settings tool")
    .expect("owner turns the switch on");
    crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "link_system_github_repository",
        &serde_json::json!({ "system_id": system_id, "repository_id": "123456", "repository": "fideslayer/registry" }),
    )
    .await
    .expect("system tool")
    .expect("repository linked");
    let recorded = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "record_not_applicable",
        &serde_json::json!({ "system_id": system_id, "pr_number": 7, "head_sha": sha, "reason": "docs only" }),
    )
    .await
    .expect("system tool")
    .expect("authorized record");
    assert_eq!(recorded["content"][0]["json"]["record"]["reason"], "docs only");

    let read = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "get_not_applicable",
        &serde_json::json!({ "system_id": system_id, "pr_number": 7, "sha": sha }),
    )
    .await
    .expect("system tool")
    .expect("authorized read");
    assert_eq!(read["content"][0]["json"]["not_applicable"]["reason"], "docs only");
    server.abort();
    drop_state(state);
}
