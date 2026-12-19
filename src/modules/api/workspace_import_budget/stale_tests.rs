use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn unchanged_approval_becoming_a_write_is_stale_and_stays_pending() {
    let (state, url, tasks) = setup().await;
    let document = oversized(&state);
    let (status, plan) = post(&url, "/plan", &document).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{plan}");
    let mut flow = state
        .with_db(load_flows_for_test)
        .expect("flows")
        .into_iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("flow");
    flow.instructions = "Changed concurrently".to_string();
    state
        .with_db(|db| save_flow_for_test(db, &flow))
        .expect("concurrent update");
    let id = plan["plan_id"].as_str().expect("plan id");
    let (status, body) = post(
        &url,
        &format!("/plans/{id}/decision"),
        &serde_json::json!({"decision": "approve"}),
    )
    .await;
    assert_eq!(status, reqwest::StatusCode::CONFLICT, "{body}");
    assert!(body["error"].as_str().expect("error").contains("stale"));
    state
        .with_db(|db| {
            let status: String = db
                .query_one(
                    "SELECT status FROM workspace_import_plans WHERE id::text = $1",
                    &[&id],
                )?
                .get(0);
            assert_eq!(status, "pending");
            Ok(())
        })
        .expect("pending readback");
    assert!(state
        .with_db(load_flows_for_test)
        .expect("flows")
        .iter()
        .any(|saved| saved.id == flow.id && saved.instructions == flow.instructions));
    finish(state, tasks);
}
