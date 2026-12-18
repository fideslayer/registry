use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn legacy_pending_over_budget_writes_approve_with_warning() {
    for create in [true, false] {
        let (state, url, tasks) = setup().await;
        let mut document = oversized(&state);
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
        let request = serde_json::from_value(document.clone()).expect("request");
        let (id, _) = legacy_import_plan_for_test(&state, &request).expect("legacy plan");
        let (status, body) = post(
            &url,
            &format!("/plans/{id}/decision"),
            &serde_json::json!({"decision": "approve"}),
        )
        .await;
        assert_eq!(status, reqwest::StatusCode::OK, "{body}");
        assert_eq!(body["status"], "applied");
        let warnings = body["result"]["warnings"].as_array().expect("warnings");
        assert_eq!(warnings.len(), 1, "{body}");
        assert_eq!(warnings[0]["code"], "flow_instructions_budget");
        let flows = state.with_db(load_flows_for_test).expect("flows");
        let name = document["systems"][0]["flows"][1]["name"]
            .as_str()
            .expect("name");
        let saved = flows
            .iter()
            .find(|flow| flow.name == name)
            .expect("saved Flow");
        assert_eq!(
            saved.instructions,
            document["systems"][0]["flows"][1]["instructions"]
                .as_str()
                .expect("instructions")
        );
        finish(state, tasks);
    }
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
