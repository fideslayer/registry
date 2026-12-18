use super::*;

#[test]
fn database_failure_rolls_back_new_system_and_flow() {
    let state = Arc::new(
        AppState::new(workspace_export_test_settings(
            std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            String::new(),
        ))
        .expect("state"),
    );
    state.with_db(|db| {
        db.batch_execute("CREATE FUNCTION reject_test_flow() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'test persistence failure'; END $$; CREATE TRIGGER reject_test_flow BEFORE INSERT ON flows FOR EACH ROW EXECUTE FUNCTION reject_test_flow()")?;
        Ok(())
    }).expect("failure fixture");
    let document = request();
    assert_eq!(
        import_plan_for_test(&state, &document).expect("plan")["valid"],
        true
    );
    assert!(apply_import_for_test(&state, "workspace-main", &document).is_err());
    state
        .with_db(|db| {
            let systems: i64 = db.query_one("SELECT count(*) FROM systems", &[])?.get(0);
            let flows: i64 = db.query_one("SELECT count(*) FROM flows", &[])?.get(0);
            assert_eq!(systems, 0);
            assert_eq!(flows, 0);
            Ok(())
        })
        .expect("rollback readback");
}

#[test]
fn duplicate_document_systems_and_environment_owners_block_import() {
    let state = Arc::new(
        AppState::new(workspace_export_test_settings(
            std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            String::new(),
        ))
        .expect("state"),
    );
    let mut document = request();
    document.systems.push(document.systems[0].clone());
    assert_eq!(
        import_plan_for_test(&state, &document).expect("plan")["valid"],
        false
    );
    assert!(apply_import_for_test(&state, "workspace-main", &document).is_err());
    document.systems[1].name = "Other".to_string();
    let plan = import_plan_for_test(&state, &document).expect("plan");
    assert_eq!(plan["valid"], false);
    assert_eq!(
        plan["blockers"][0]["code"],
        "ambiguous_environment_identity"
    );
    assert!(apply_import_for_test(&state, "workspace-main", &document).is_err());
    assert!(state
        .with_db(load_flows_for_test)
        .expect("flows")
        .is_empty());
}
