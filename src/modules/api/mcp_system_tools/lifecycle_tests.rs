#[tokio::test(flavor = "multi_thread")]
async fn mcp_system_create_then_delete_hides_it() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-mcp-life-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "mcp-system-lifecycle");
    let headers = signed_gateway_headers(GATEWAY_SECRET, "gw-mcp-life-1", "workspace-main", now(), "mcpl1");
    let st = &state;
    let hd = &headers;
    let created = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "create_system",
        &serde_json::json!({ "name": "Lifecycle", "workspace_id": "workspace-main" }),
    )
    .await
    .expect("system tool")
    .expect("authorized create");
    let system_id = created["content"][0]["json"]["system"]["id"]
        .as_str()
        .expect("created System id")
        .to_string();

    let deleted = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "delete_system",
        &serde_json::json!({ "system_id": system_id }),
    )
    .await
    .expect("system tool")
    .expect("authorized delete");
    assert_eq!(deleted["content"][0]["json"]["deleted"], true);

    let gone = crate::modules::api::service::mcp_tools_systems::systems_tool_call(
        st,
        hd,
        "get_system",
        &serde_json::json!({ "system_id": system_id }),
    )
    .await
    .expect("system tool");
    assert!(gone.is_err(), "deleted System is not readable");
    server.abort();
    drop_state(state);
}
