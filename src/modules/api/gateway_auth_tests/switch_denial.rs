// Not-applicable switch refusals for signed identities: wrong workspace and no identity at all

#[tokio::test(flavor = "multi_thread")]
async fn signed_owner_of_another_workspace_cannot_change_the_switch() {
    let routes = service_action_route("gw-owner", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "switch-wrong-workspace");

    let error = put_not_applicable_setting(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-owner", "other-workspace", now(), "sw4"),
        Json(NotApplicableSetting { allow_not_applicable_validation: true }),
    )
    .await
    .expect_err("signed workspace must match the destination");
    assert!(matches!(error, ApiError::Forbidden));
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn unsigned_request_without_bearer_is_unauthorized() {
    let routes = service_action_route("gw-owner", "workspace-main", true).merge(switch_roles_route());
    let (auth_address, server) = spawn_auth_mock(routes).await;
    let state = state_for(auth_address, "switch-unsigned");

    let error = put_not_applicable_setting(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        HeaderMap::new(),
        Json(NotApplicableSetting { allow_not_applicable_validation: true }),
    )
    .await
    .expect_err("no bearer and no signed identity");
    assert!(matches!(error, ApiError::Unauthorized));
    server.abort();
    drop_state(state);
}
