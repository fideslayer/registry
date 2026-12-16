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
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
            plan_approval: Default::default(),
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
        None,
        None,
        None,
    );

    assert!(result.is_err(), "{result:?}");
    let stored = systems_repository::load_system(&state, system_id)
        .expect("load system")
        .expect("system exists");
    assert_eq!(stored.name, "Original");
    server.abort();
    drop_state(state);
}
