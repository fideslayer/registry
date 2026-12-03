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

#[tokio::test(flavor = "multi_thread")]
async fn update_system_rejects_human_review_and_leaves_system_unchanged() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-4", "workspace-main", true)).await;
    let state = state_for(auth_address, "update-system-human-review");
    let system_id = "00000000-0000-0000-0000-00000000000b";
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

    let result = update_system(
        axum::extract::State(Arc::clone(&state)),
        Path(system_id.to_string()),
        signed_gateway_headers(GATEWAY_SECRET, "gw-user-4", "workspace-main", now(), "n10"),
        Json(UpdateSystemRequest {
            name: "Renamed".to_string(),
            pr_gate_approval: Some(PrGateApproval::HumanReview),
        }),
    )
    .await;

    assert!(
        matches!(result, Err(ApiError::UnprocessableEntity(_))),
        "{:?}",
        result.err()
    );
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.name, "Original");
    assert_eq!(stored.pr_gate_approval, PrGateApproval::default());
    server.abort();
    drop_state(state);
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_gate_update_rolls_back_the_rename() {
    let (auth_address, server) =
        spawn_auth_mock(service_action_route("gw-user-5", "workspace-main", true)).await;
    let state = state_for(auth_address, "update-system-rollback");
    let system_id = "00000000-0000-0000-0000-00000000000c";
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
    // Make the gate update fail only for this probe name, so the rename already ran.
    state
        .with_db(|db| {
            db.batch_execute(
                "CREATE OR REPLACE FUNCTION reject_rollback_probe() RETURNS trigger AS $$
                 BEGIN
                   IF NEW.name = 'rollback-probe' AND NEW.pr_gate_approval = 'human_review' THEN
                     RAISE EXCEPTION 'gate probe';
                   END IF;
                   RETURN NEW;
                 END $$ LANGUAGE plpgsql;
                 DROP TRIGGER IF EXISTS reject_rollback_probe ON systems;
                 CREATE TRIGGER reject_rollback_probe BEFORE UPDATE ON systems
                   FOR EACH ROW EXECUTE FUNCTION reject_rollback_probe();",
            )?;
            Ok(())
        })
        .expect("probe installed");

    let result = systems_repository::update_system_name_and_gate(
        &state,
        system_id,
        "rollback-probe",
        Some(PrGateApproval::HumanReview),
    );

    assert!(result.is_err(), "{result:?}");
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.name, "Original");
    server.abort();
    drop_state(state);
}
