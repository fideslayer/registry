#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_rejects_when_internal_service_credential_is_wrong() {
    // Registry's own configured X-Auth-Service-Key does not match what Auth Service
    // expects; a valid gateway signature must not compensate for a bad service secret.
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_with_wrong_service_key("export-badkey", auth_address);
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), "n6"),
    )
    .await;

    assert!(
        result.is_err(),
        "wrong service credential must fail closed: {result:?}"
    );
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn export_workspace_unaffected_bearer_path_still_authorizes() {
    // Regression guard: browser callers presenting a normal bearer token are unaffected.
    let (auth_address, server) = spawn_auth_mock(
        Router::new()
            .route(
                "/v1/workspaces/workspace-main",
                get(|| async { Json(serde_json::json!({"id": "workspace-main"})) }),
            )
            .route(
                "/v1/authorize",
                post(|Json(_body): Json<serde_json::Value>| async move {
                    Json(serde_json::json!({ "allow": true }))
                }),
            ),
    )
    .await;
    let state = state_for(auth_address, "export-bearer");
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");

    let result = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        auth_test_support::auth_headers("caller-token"),
    )
    .await;

    assert!(
        result.is_ok(),
        "unmodified bearer path must still authorize: {result:?}"
    );
    server.abort();
    drop_state(state);
}
