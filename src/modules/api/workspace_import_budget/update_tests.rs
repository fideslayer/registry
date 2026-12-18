use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn mermaid_only_flow_update_still_checks_the_stored_instruction_budget() {
    let (state, url, tasks) = setup().await;
    let document = oversized(&state);
    let response = reqwest::Client::new()
        .put(format!("{url}/api/v1/flows/flow-checkout"))
        .bearer_auth("caller-token")
        .json(&serde_json::json!({"mermaid_flowchart": "flowchart TD\nA --> B"}))
        .send()
        .await
        .expect("HTTP");
    let status = response.status();
    let body: serde_json::Value = response.json().await.expect("body");
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{body}");
    assert!(body["error"]
        .as_str()
        .expect("error")
        .contains("flow_instructions_budget"));
    let flow = state
        .with_db(load_flows_for_test)
        .expect("flows")
        .into_iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("flow");
    assert_eq!(
        flow.mermaid_flowchart,
        document["systems"][0]["flows"][0]["mermaid_flowchart"]
    );
    finish(state, tasks);
}
