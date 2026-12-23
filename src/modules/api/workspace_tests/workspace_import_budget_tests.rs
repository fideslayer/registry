include!("../workspace_import_budget/test_support.rs");
#[path = "../workspace_import_budget/approval_tests.rs"]
mod approval_tests;
#[path = "../workspace_import_budget/handbook_tests.rs"]
mod handbook_tests;
#[path = "../workspace_import_budget/stale_tests.rs"]
mod stale_tests;
#[path = "../workspace_import_budget/update_tests.rs"]
mod update_tests;
#[path = "../workspace_import_budget/variant_tests.rs"]
mod variant_tests;
#[path = "../workspace_import_budget/warning_tests.rs"]
mod warning_tests;

#[tokio::test(flavor = "multi_thread")]
async fn oversized_unchanged_flow_succeeds_over_http_without_saving() {
    let (state, url, tasks) = setup().await;
    let document = oversized(&state);
    state.with_db(|db| {
        db.batch_execute("CREATE FUNCTION reject_flow_write() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'unchanged flow must not be saved'; END $$; CREATE TRIGGER reject_flow_write BEFORE INSERT OR UPDATE ON flows FOR EACH ROW EXECUTE FUNCTION reject_flow_write()")?;
        Ok(())
    }).expect("write trap");
    let (status, plan) = post(&url, "/plan", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{plan}");
    assert_eq!(plan["summary"]["flows_unchanged"], 1);
    let (status, body) = post(&url, "", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    let suffix = format!(
        "/plans/{}/decision",
        plan["plan_id"].as_str().expect("plan id")
    );
    let (status, body) = post(&url, &suffix, &serde_json::json!({"decision": "approve"})).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    assert_eq!(body["status"], "applied");
    finish(state, tasks);
}
