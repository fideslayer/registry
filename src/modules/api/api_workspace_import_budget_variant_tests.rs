use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn oversized_creates_updates_and_cross_identity_imports_warn_and_import() {
    for variant in [
        "new-system",
        "new-name",
        "instructions",
        "mermaid",
        "duplicate",
        "mixed",
    ] {
        let (state, url, tasks) = setup().await;
        let mut document = oversized(&state);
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
        let (status, plan) = post(&url, "/plan", &document).await;
        assert_eq!(status, reqwest::StatusCode::OK, "{variant}: {plan}");
        assert!(
            plan["warnings"]
                .as_array()
                .expect("warnings")
                .iter()
                .any(|warning| warning["code"] == "flow_instructions_budget"),
            "{variant}: {plan}"
        );
        // Duplicate identities stay blocked by identity rules, not by the budget.
        let expected = if variant == "duplicate" {
            reqwest::StatusCode::CONFLICT
        } else {
            reqwest::StatusCode::OK
        };
        let (status, body) = post(&url, "", &document).await;
        assert_eq!(status, expected, "{variant}: {body}");
        finish(state, tasks);
    }
}
