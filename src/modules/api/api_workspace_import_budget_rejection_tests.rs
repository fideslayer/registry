use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn oversized_creates_updates_and_cross_identity_imports_fail_atomically() {
    let (state, url, tasks) = setup().await;
    let original = oversized(&state);
    let before =
        serde_json::to_value(state.with_db(load_flows_for_test).expect("flows")).expect("json");
    for variant in [
        "new-system",
        "new-name",
        "instructions",
        "mermaid",
        "duplicate",
        "mixed",
    ] {
        let mut document = original.clone();
        match variant {
            "new-system" => document["systems"][0]["name"] = "New System".into(),
            "new-name" => document["systems"][0]["flows"][0]["name"] = "New Flow".into(),
            "instructions" => {
                document["systems"][0]["flows"][0]["instructions"] = "changed\n".repeat(21).into();
            }
            "mermaid" => {
                document["systems"][0]["flows"][0]["mermaid_flowchart"] =
                    "flowchart TD\nA --> B".into();
            }
            "duplicate" => {
                let flow = document["systems"][0]["flows"][0].clone();
                document["systems"][0]["flows"]
                    .as_array_mut()
                    .expect("flows")
                    .push(flow);
            }
            "mixed" => {
                let mut invalid = document["systems"][0]["flows"][0].clone();
                invalid["name"] = "Invalid new flow".into();
                document["systems"][0]["flows"].as_array_mut().expect("flows").extend([
                    serde_json::json!({"name": "Valid new flow", "instructions": "One action."}), invalid]);
                document["systems"][0]["environments"] =
                    serde_json::json!({"new-env": {"prompt": "Must not persist"}});
            }
            _ => assert_eq!(variant, "mixed"),
        }
        for suffix in ["/plan", ""] {
            let (status, body) = post(&url, suffix, &document).await;
            assert_eq!(
                status,
                reqwest::StatusCode::BAD_REQUEST,
                "{variant} {suffix}: {body}"
            );
            assert!(body["error"]
                .as_str()
                .expect("error")
                .contains("flow_instructions_budget"));
        }
    }
    assert_eq!(
        before,
        serde_json::to_value(state.with_db(load_flows_for_test).expect("flows")).expect("json")
    );
    state
        .with_db(|db| {
            let expected_counts: [(&str, i64); 2] = [("systems", 2), ("workspace_import_plans", 0)];
            for (table, expected) in expected_counts {
                let count: i64 = db
                    .query_one(&format!("SELECT count(*) FROM {table}"), &[])?
                    .get(0);
                assert_eq!(count, expected);
            }
            Ok(())
        })
        .expect("atomic readback");
    assert_eq!(
        state
            .with_db(load_environment_settings_for_test)
            .expect("environments")
            .environments
            .len(),
        1
    );
    finish(state, tasks);
}
