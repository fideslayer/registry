use super::*;
include!("api_workspace_export_test_support.rs");

fn request() -> WorkspaceImport {
    serde_json::from_value(serde_json::json!({
        "version": "2.0.0", "systems": [{"name": "Checkout", "flows": [{
            "name": "Checkout flow", "instructions": "Complete checkout.",
            "mermaid_flowchart": "flowchart TD\nStart --> Complete"
        }], "environments": {"staging": {"prompt": "Use staging checkout."}}}]
    }))
    .expect("portable request")
}

#[test]
fn repeated_import_preserves_identity_and_updates_in_place() {
    let state = Arc::new(
        AppState::new(workspace_export_test_settings(
            std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            String::new(),
        ))
        .expect("state"),
    );
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let mut document = request();
    let mut linked = state
        .with_db(load_flows_for_test)
        .expect("flows")
        .into_iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("checkout");
    linked.report_ids = vec!["retained-report".to_string()];
    state
        .with_db(|db| save_flow_for_test(db, &linked))
        .expect("linked flow");
    let before = state.with_db(load_flows_for_test).expect("flows");
    let plan = import_plan_for_test(&state, &document).expect("plan");
    assert_eq!(plan["summary"]["flows_unchanged"], 1);
    assert_eq!(plan["summary"]["flows_create"], 0);
    apply_import_for_test(&state, "workspace-main", &document).expect("first apply");
    apply_import_for_test(&state, "workspace-main", &document).expect("second apply");
    assert_eq!(
        serde_json::to_value(state.with_db(load_flows_for_test).expect("flows")).expect("json"),
        serde_json::to_value(&before).expect("json")
    );
    document.systems[0].flows[0].instructions = "Updated checkout.".to_string();
    document.systems[0]
        .environments
        .get_mut("staging")
        .expect("environment")
        .prompt = "Updated staging".to_string();
    let plan = import_plan_for_test(&state, &document).expect("plan");
    assert_eq!(plan["summary"]["flows_update"], 1);
    assert_eq!(plan["summary"]["environments_update"], 1);
    apply_import_for_test(&state, "workspace-main", &document).expect("update");
    let after = state.with_db(load_flows_for_test).expect("flows");
    let flow = after
        .iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("same identity");
    assert_eq!(flow.instructions, "Updated checkout.");
    assert_eq!(flow.report_ids, vec!["retained-report"]);
    assert_eq!(flow.created_at, "2026-01-02T00:00:00Z");
    assert_eq!(after.len(), before.len());
    assert_eq!(
        import_plan_for_test(&state, &document).expect("plan")["summary"]["flows_unchanged"],
        1
    );
}

#[path = "api_workspace_import_atomic_tests.rs"]
mod atomic_tests;
#[path = "api_workspace_import_conflict_tests.rs"]
mod conflict_tests;
