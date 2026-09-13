// Read path: GET /api/v1/workspaces/{workspace_id}/export (require_workspace_membership)

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_authorizes_signed_gateway_identity_for_matching_workspace() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "export-green");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), "n1"),
    )
    .await;

    assert!(
        result.is_ok(),
        "signed gateway identity matching workspace membership must be authorized: {result:?}"
    );
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_signed_gateway_identity_for_a_different_workspace() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "export-mismatch");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    // Signature is valid and fresh, but was issued for a different workspace than the
    // one being requested: workspace binding must still reject this.
    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-other", now(), "n2"),
    )
    .await;

    assert!(matches!(result, Err(ApiError::Forbidden)), "{result:?}");
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_tampered_signature() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "export-tampered");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let mut headers =
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), "n3");
    headers.insert(
        "x-fideslayer-context-workspace-id",
        "workspace-main-tampered".parse().unwrap(),
    );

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
