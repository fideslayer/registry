#[tokio::test(flavor = "multi_thread")]
async fn update_system_turns_enforcement_off_and_keeps_it_when_omitted() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-enf-1", "workspace-main", true)).await;
    let state = state_for(auth_address, "enforcement-update");
    let system_id = "00000000-0000-0000-0000-0000000000e1";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Gate".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        },
    )
    .expect("seed system");

    let off = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-enf-1", "workspace-main", now(), "e2"),
        Json(UpdateSystemRequest {
            name: "Gate".to_string(),
            pr_gate_approval: None,
            approval_scope: None,
            pr_gate_enforcement: Some(false),
            plan_approval: None,
        }),
    )
    .await
    .expect("authorized update")
    .0;
    assert!(!off.pr_gate_enforcement);

    let kept = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-enf-1", "workspace-main", now(), "e3"),
        Json(UpdateSystemRequest {
            name: "Renamed".to_string(),
            pr_gate_approval: None,
            approval_scope: None,
            pr_gate_enforcement: None,
            plan_approval: None,
        }),
    )
    .await
    .expect("update without enforcement")
    .0;
    assert!(!kept.pr_gate_enforcement);
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert!(!stored.pr_gate_enforcement);
    server.abort();
    drop_state(state);
}
