// Write path via require_system_action (SystemAction::EditSystem): PUT /api/v1/systems/{id}

#[tokio::test(flavor = "multi_thread")]
async fn update_system_persists_edit_for_authorized_signed_gateway_identity() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-3", "workspace-main", true)).await;
    let state = state_for(auth_address, "update-system-green");
    let system_id = "00000000-0000-0000-0000-000000000009";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Original".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
        },
    )
    .expect("seed system");

    let updated = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-3", "workspace-main", now(), "n9"),
        Json(UpdateSystemRequest {
            name: "Renamed".to_string(),
            pr_gate_approval: None,
        }),
    )
    .await
    .expect("authorized update")
    .0;

    assert_eq!(updated.name, "Renamed");
    server.abort();
    drop_state(state);
}
