use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn exact_handbook_legacy_flows_import_unchanged_without_writes() {
    let (state, url, tasks) = setup().await;
    let document: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/handbook-import.json"
    ))
    .expect("Handbook");
    let request: WorkspaceImport =
        serde_json::from_value(document.clone()).expect("portable document");
    // Seed pre-policy records directly, not through a budget-exempt product API.
    apply_import_for_test(&state, "workspace-main", &request).expect("legacy fixture");
    let before =
        serde_json::to_value(state.with_db(load_flows_for_test).expect("flows")).expect("json");
    state.with_db(|db| {
        db.batch_execute("CREATE FUNCTION reject_flow_write() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'Handbook flows must not be saved'; END $$; CREATE TRIGGER reject_flow_write BEFORE INSERT OR UPDATE ON flows FOR EACH ROW EXECUTE FUNCTION reject_flow_write()")?;
        Ok(())
    }).expect("write trap");
    let (status, plan) = post(&url, "/plan", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{plan}");
    assert_eq!(plan["summary"]["flows_unchanged"], 28);
    assert_eq!(plan["summary"]["flows_create"], 0);
    assert_eq!(plan["summary"]["flows_update"], 0);
    let (status, body) = post(&url, "", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    let id = plan["plan_id"].as_str().expect("id");
    let (status, body) = post(
        &url,
        &format!("/plans/{id}/decision"),
        &serde_json::json!({"decision": "approve"}),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    assert_eq!(
        before,
        serde_json::to_value(state.with_db(load_flows_for_test).expect("flows")).expect("json")
    );
    finish(state, tasks);
}
