use super::*;
#[test]
fn ambiguous_names_block_every_write() {
    let state = Arc::new(
        AppState::new(workspace_export_test_settings(
            std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            String::new(),
        ))
        .expect("state"),
    );
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let mut document = request();
    let duplicate = document.systems[0].flows[0].clone();
    document.systems[0].flows.push(duplicate);
    assert_eq!(
        import_plan_for_test(&state, &document).expect("plan")["valid"],
        false
    );
    assert!(apply_import_for_test(&state, "workspace-main", &document).is_err());
    assert_eq!(state.with_db(load_flows_for_test).expect("flows").len(), 2);
    document.systems[0].flows.pop();
    let mut duplicate = state
        .with_db(load_flows_for_test)
        .expect("flows")
        .into_iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("flow");
    duplicate.id = "duplicate".to_string();
    state
        .with_db(|db| save_flow_for_test(db, &duplicate))
        .expect("duplicate fixture");
    assert_eq!(
        import_plan_for_test(&state, &document).expect("plan")["flows"][0]["action"],
        "conflict"
    );
    assert!(apply_import_for_test(&state, "workspace-main", &document).is_err());
    assert_eq!(state.with_db(load_flows_for_test).expect("flows").len(), 3);
}
