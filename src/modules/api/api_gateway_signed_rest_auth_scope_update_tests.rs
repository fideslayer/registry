#[tokio::test(flavor = "multi_thread")]
async fn update_system_sets_pull_request_scope_and_keeps_it_when_omitted() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-scope-2", "workspace-main", true)).await;
    let state = state_for(auth_address, "scope-update");
    let system_id = "00000000-0000-0000-0000-0000000000c1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Scoped".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::HeadCommit,
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        },
    )
    .expect("seed system");

    let updated = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-scope-2", "workspace-main", now(), "s2"),
        Json(UpdateSystemRequest {
            name: "Scoped".to_string(),
            pr_gate_approval: None,
            approval_scope: Some("pull_request".to_string()),
            pr_gate_enforcement: None,
            plan_approval: None,
        }),
    )
    .await
    .expect("authorized update")
    .0;
    assert_eq!(updated.approval_scope, ApprovalScope::PullRequest);

    let kept = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-scope-2", "workspace-main", now(), "s3"),
        Json(UpdateSystemRequest {
            name: "Renamed".to_string(),
            pr_gate_approval: None,
            approval_scope: None,
            pr_gate_enforcement: None,
            plan_approval: None,
        }),
    )
    .await
    .expect("update without scope")
    .0;

    assert_eq!(kept.name, "Renamed");
    assert_eq!(kept.approval_scope, ApprovalScope::PullRequest);
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.approval_scope, ApprovalScope::PullRequest);
    server.abort();
    drop_state(state);
}
