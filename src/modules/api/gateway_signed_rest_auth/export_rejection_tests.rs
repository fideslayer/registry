#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_expired_signature() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "export-expired");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now() - 3600, "n4"),
    )
    .await;

    assert!(matches!(result, Err(ApiError::Unauthorized)), "{result:?}");
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_nonmember_gateway_subject() {
    // Auth Service is authoritative: even a validly signed context is rejected when
    // Auth Service's own membership record says this subject is not a member.
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", false)).await;
    let state = state_for(auth_address, "export-nonmember");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), "n5"),
    )
    .await;

    assert!(matches!(result, Err(ApiError::Forbidden)), "{result:?}");
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_api_key_alone_without_a_signed_context() {
    // A caller holding only the shared downstream API key, with no signature at all,
    // must never be treated as an authenticated identity.
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "export-apikey-alone");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let mut headers = HeaderMap::new();
    headers.insert("x-mcp-api-key", "some-downstream-api-key".parse().unwrap());

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        headers,
    )
    .await;

    assert!(matches!(result, Err(ApiError::Unauthorized)), "{result:?}");
    server.abort();
    drop_state(state);
}
