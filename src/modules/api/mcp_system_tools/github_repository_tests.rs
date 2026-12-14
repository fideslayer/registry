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
        let st = &state;
        let hd = &headers;
        async move {
            crate::modules::api::service::mcp_tools_systems::systems_tool_call(st, hd, name, &args)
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
