#[tokio::test(flavor = "multi_thread")]
async fn update_system_rejects_unknown_approval_scope_as_bad_request() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-scope-3", "workspace-main", true)).await;
    let state = state_for(auth_address, "scope-invalid");
    let system_id = "00000000-0000-0000-0000-0000000000c2";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Original".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::HeadCommit,
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        },
    )
    .expect("seed system");

    let result = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-scope-3", "workspace-main", now(), "s4"),
        Json(UpdateSystemRequest {
            name: "Renamed".to_string(),
            pr_gate_approval: None,
            approval_scope: Some("every_commit".to_string()),
            pr_gate_enforcement: None,
            plan_approval: None,
        }),
    )
    .await;

    assert!(
        matches!(result, Err(ApiError::BadRequest(_))),
        "{:?}",
        result.err()
    );
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.name, "Original");
    assert_eq!(stored.approval_scope, ApprovalScope::HeadCommit);
    server.abort();
    drop_state(state);
}
