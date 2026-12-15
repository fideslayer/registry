#[tokio::test(flavor = "multi_thread")]
async fn mcp_owner_turns_the_not_applicable_switch_on_and_reads_it_back() {
    let routes = service_action_route("gw-owner-mcp", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "mcp-switch-owner");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-owner-mcp", "workspace-main", now(), "mcpsw1");
    let st = &state;
    let hd = &headers;
    let saved = crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "put_not_applicable_setting",
        &serde_json::json!({ "workspace_id": "workspace-main", "allow_not_applicable_validation": true }),
    )
    .await
    .expect("settings tool")
    .expect("owner turns the switch on");
    assert_eq!(saved["content"][0]["json"]["setting"]["allow_not_applicable_validation"], true);

    let read = crate::modules::api::service::mcp_tools_settings::settings_tool_call(
        st,
        hd,
        "get_not_applicable_setting",
        &serde_json::json!({ "workspace_id": "workspace-main" }),
    )
    .await
    .expect("settings tool")
    .expect("member reads the switch");
    assert_eq!(read["content"][0]["json"]["setting"]["allow_not_applicable_validation"], true);
    server.abort();
    drop_state(state);
}
