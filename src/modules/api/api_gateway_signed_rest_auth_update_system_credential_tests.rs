#[tokio::test(flavor = "multi_thread")]
async fn update_system_rejects_when_internal_service_credential_is_wrong_and_leaves_name_unchanged()
{
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-3", "workspace-main", true)).await;
    let state = state_with_wrong_service_key("update-badkey", auth_address);
    let system_id = "00000000-0000-0000-0000-000000000010";
    save_system_for_test(
        &state,
        &System {
            id: system_id.to_string(),
            name: "Original".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
        },
    )
    .expect("seed system");

    let result = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-3", "workspace-main", now(), "n10"),
        Json(UpdateSystemRequest {
            name: "ShouldNotApply".to_string(),
            pr_gate_approval: None,
            approval_scope: None,
            pr_gate_enforcement: None,
            plan_approval: None,
        }),
    )
    .await;

    assert!(
        result.is_err(),
        "wrong service credential must fail closed: {result:?}"
    );
    let parsed_id = uuid::Uuid::parse_str(system_id).expect("system UUID");
    assert_eq!(
        state
            .with_db(|db| Ok(db
                .query_one("SELECT name FROM systems WHERE id = $1", &[&parsed_id])?
                .try_get::<_, String>(0)?))
            .expect("stored system name"),
        "Original",
        "rejected write must leave persisted data unchanged"
    );
    server.abort();
    drop_state(state);
}
