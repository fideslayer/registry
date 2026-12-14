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

#[tokio::test(flavor = "multi_thread")]
async fn mcp_github_repository_link_reads_back_and_unlinks() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-mcp-repo-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "mcp-github-repository");
    let system_id = "00000000-0000-0000-0000-0000000000b1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Repo".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("seed system");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-mcp-repo-1", "workspace-main", now(), "mcpr1");
    let tool = |name: &'static str, args: serde_json::Value| {
        let state = &state;
        let headers = &headers;
        async move {
            crate::modules::api::service::mcp_tools_systems::systems_tool_call(state, headers, name, &args)
                .await
                .expect("system tool")
        }
    };
    let link_args = serde_json::json!({
        "system_id": system_id,
        "repository_id": "123456",
        "repository": "fideslayer/registry"
    });
    let linked = tool("link_system_github_repository", link_args).await.expect("authorized link");
    assert_eq!(linked["content"][0]["json"]["link"]["repository"], "fideslayer/registry");

    let read = tool("get_system_github_repository", serde_json::json!({ "system_id": system_id }))
        .await
        .expect("authorized read");
    assert_eq!(read["content"][0]["json"]["link"]["repository_id"], "123456");

    tool("unlink_system_github_repository", serde_json::json!({ "system_id": system_id }))
        .await
        .expect("authorized unlink");
    let gone = tool("get_system_github_repository", serde_json::json!({ "system_id": system_id })).await;
    assert!(gone.is_err(), "unlinked System has no repository link");
    server.abort();
    drop_state(state);
}
