use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn over_budget_new_flow_plans_one_warning_and_approves_unchanged() {
    let (state, url, tasks) = setup().await;
    let instructions = "line\n".repeat(21);
    let document = serde_json::json!({"version": "2.0.0", "systems": [{"name": "Checkout", "flows": [
        {"name": "Warned flow", "instructions": instructions}], "environments": {}}]});
    let (status, plan) = post(&url, "/plan", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{plan}");
    let warnings = plan["warnings"].as_array().expect("warnings");
    assert_eq!(warnings.len(), 1, "{plan}");
    assert_eq!(warnings[0]["code"], "flow_instructions_budget");
    assert_eq!(warnings[0]["system"], "Checkout");
    assert_eq!(warnings[0]["flow"], "Warned flow");
    assert!(warnings[0]["rows"].as_u64().expect("rows") > 20);
    assert_eq!(warnings[0]["limit"], 20);
    let id = plan["plan_id"].as_str().expect("plan id");
    let (status, body) = post(
        &url,
        &format!("/plans/{id}/decision"),
        &serde_json::json!({"decision": "approve"}),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    assert_eq!(body["status"], "applied");
    let flows = state.with_db(load_flows_for_test).expect("flows");
    let saved = flows
        .iter()
        .find(|flow| flow.name == "Warned flow")
        .expect("saved Flow");
    assert_eq!(saved.instructions, instructions);
    finish(state, tasks);
}

#[tokio::test(flavor = "multi_thread")]
async fn direct_import_of_over_budget_flow_returns_one_warning() {
    let (state, url, tasks) = setup().await;
    let document = serde_json::json!({"version": "2.0.0", "systems": [{"name": "Checkout", "flows": [
        {"name": "Direct flow", "instructions": "line\n".repeat(21)}], "environments": {}}]});
    let (status, body) = post(&url, "", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{body}");
    let warnings = body["warnings"].as_array().expect("warnings");
    assert_eq!(warnings.len(), 1, "{body}");
    assert_eq!(warnings[0]["code"], "flow_instructions_budget");
    assert_eq!(warnings[0]["flow"], "Direct flow");
    let flows = state.with_db(load_flows_for_test).expect("flows");
    assert!(flows.iter().any(|flow| flow.name == "Direct flow"));
    finish(state, tasks);
}
