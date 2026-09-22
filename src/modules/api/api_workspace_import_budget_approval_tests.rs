use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn legacy_pending_writes_cannot_bypass_budgets_at_approval() {
    let (state, url, tasks) = setup().await;
    let original = oversized(&state);
    for create in [true, false] {
        let mut document = original.clone();
        if create {
            document["systems"][0]["flows"][0]["name"] = "New oversized Flow".into();
        } else {
            document["systems"][0]["flows"][0]["mermaid_flowchart"] =
                "flowchart TD\nA --> B".into();
        }
        document["systems"][0]["flows"]
            .as_array_mut()
            .expect("flows")
            .insert(
                0,
                serde_json::json!({"name": "Valid sibling", "instructions": "One action."}),
            );
        let request = serde_json::from_value(document).expect("request");
        let (id, _) = legacy_import_plan_for_test(&state, &request).expect("legacy plan");
        let (status, body) = post(
            &url,
            &format!("/plans/{id}/decision"),
            &serde_json::json!({"decision": "approve"}),
        )
        .await;
        assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{body}");
        assert!(body["error"]
            .as_str()
            .expect("error")
            .contains("flow_instructions_budget"));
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
            .expect("pending");
    }
    assert_eq!(state.with_db(load_flows_for_test).expect("flows").len(), 2);
    finish(state, tasks);
}

#[tokio::test(flavor = "multi_thread")]
async fn import_validation_fingerprint_rejects_unchanged_to_write_transition() {
    let (state, _url, tasks) = setup().await;
    let request = serde_json::from_value(oversized(&state)).expect("request");
    let (_, fingerprint) = legacy_import_plan_for_test(&state, &request).expect("plan");
    import_fingerprint_for_test(&state, &request, &fingerprint).expect("unchanged snapshot");
    let mut flow = state
        .with_db(load_flows_for_test)
        .expect("flows")
        .into_iter()
        .find(|flow| flow.id == "flow-checkout")
        .expect("flow");
    flow.instructions = "Concurrent edit".to_string();
    state
        .with_db(|db| save_flow_for_test(db, &flow))
        .expect("edit");
    assert!(matches!(
        import_fingerprint_for_test(&state, &request, &fingerprint),
        Err(ApiError::Conflict(_))
    ));
    finish(state, tasks);
}
