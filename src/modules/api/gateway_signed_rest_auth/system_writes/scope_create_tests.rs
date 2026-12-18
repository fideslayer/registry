#[tokio::test(flavor = "multi_thread")]
async fn create_system_defaults_approval_scope_to_head_commit() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-scope-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "scope-create-default");

    let created = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-scope-1", "workspace-main", now(), "s1"),
        Json(CreateSystemRequest {
            name: "Scoped".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: None,
        }),
    )
    .await
    .expect("authorized creation")
    .0;

    assert_eq!(created.approval_scope, ApprovalScope::HeadCommit);
    let stored = systems_repository::load_system(&state, &created.id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.approval_scope, ApprovalScope::HeadCommit);
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn create_system_rejects_unknown_approval_scope_as_bad_request() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-scope-4", "workspace-main", true)).await;
    let state = state_for(auth_address, "scope-create-invalid");

    let result = create_system(
        axum::extract::State(Arc::clone(&state)),
        signed_gateway_headers(GATEWAY_SECRET, "gw-scope-4", "workspace-main", now(), "s5"),
        Json(CreateSystemRequest {
            name: "Rejected".to_string(),
            workspace_id: "workspace-main".to_string(),
            approval_scope: Some("branch".to_string()),
        }),
    )
    .await;

    assert!(
        matches!(result, Err(ApiError::BadRequest(_))),
        "{:?}",
        result.err()
    );
    server.abort();
    drop_state(state);
}
