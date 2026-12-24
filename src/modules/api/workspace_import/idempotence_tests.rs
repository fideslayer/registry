use super::*;
include!("../workspace_export/test_support.rs");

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

#[test]
fn shared_environments_upsert_by_key_under_the_importing_workspace() {
    let state = Arc::new(
        AppState::new(workspace_export_test_settings(
            std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
            String::new(),
        ))
        .expect("state"),
    );
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let mut document = request();
    document.shared_environments = std::collections::BTreeMap::from([(
        "shared-staging".to_string(),
        WorkspaceExportEnvironment {
            prompt: "Use the shared staging checkout.".to_string(),
        },
    )]);
    apply_import_for_test(&state, "workspace-main", &document).expect("first apply");
    document
        .shared_environments
        .get_mut("shared-staging")
        .expect("shared entry")
        .prompt = "Updated shared prompt.".to_string();
    apply_import_for_test(&state, "workspace-main", &document).expect("second apply");
    let rows = state
        .with_db(|db| {
            let rows = db.query(
                "SELECT workspace_id, environment_key, initial_prompt FROM shared_environments",
                &[],
            )?;
            Ok(rows
                .iter()
                .map(|row| {
                    (
                        row.get::<_, String>(0),
                        row.get::<_, String>(1),
                        row.get::<_, String>(2),
                    )
                })
                .collect::<Vec<_>>())
        })
        .expect("shared rows");
    assert_eq!(
        rows,
        vec![(
            "workspace-main".to_string(),
            "shared-staging".to_string(),
            "Updated shared prompt.".to_string()
        )]
    );
}

#[path = "atomic_tests.rs"]
mod atomic_tests;
#[path = "conflict_tests.rs"]
mod conflict_tests;
