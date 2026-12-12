use super::*;

fn environment() -> EnvironmentRef {
    EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
        .expect("environment reference")
}

#[test]
fn run_suite_start_response_uses_canonical_run_suite_field() {
    let run_suite = RunSuite {
        id: "run_suite-1".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout sanity" }),
        environment: environment(),
        flow_ids: vec!["flow-checkout".to_string()],
        run_ids: vec!["run-checkout".to_string()],
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };
    let response = StartRunSuiteResponse {
        run_suite,
        runs: Vec::new(),
        flows: Vec::new(),
    };

    let body = serde_json::to_value(response).unwrap();

    assert_eq!(body["run_suite"]["id"], "run_suite-1");
    assert!(body.get("release_check").is_none());
}

#[test]
fn run_suite_start_request_carries_manual_run_suite_intent() {
    let request: StartRunSuiteRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "kind": "manual", "summary": "Checkout sanity" },
        "environment": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        },
        "flow_ids": ["flow-checkout", "flow-login"]
    }))
    .unwrap();

    assert_eq!(request.environment, environment());
    assert_eq!(request.flow_ids, vec!["flow-checkout", "flow-login"]);
    assert_eq!(request.change_context["summary"], "Checkout sanity");
}

#[tokio::test(flavor = "multi_thread")]
async fn flow_delete_is_refused_while_a_run_or_run_suite_references_it() {
    use super::system_delete_assertions::assert_status;
    use super::system_delete_test_support::fixture;
    use reqwest::{Method, StatusCode};
    let (state, base) = fixture().await;
    let flow = |id: &str| Flow {
        id: id.to_string(),
        ..flow_for_test()
    };
    let suite = RunSuite {
        id: "suite-1".to_string(),
        change_context: serde_json::json!({}),
        environment: environment(),
        flow_ids: vec!["flow-suite".to_string()],
        run_ids: Vec::new(),
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };
    let mut run = stored_run_for_test();
    run.run.flow_id = "flow-run".to_string();
    state
        .with_db(|db| {
            for id in ["flow-run", "flow-suite", "flow-free"] {
                save_flow_for_test(db, &flow(id))?;
            }
            save_run_for_test(db, &run)?;
            save_run_suite(db, &suite)
        })
        .unwrap();
    let url = |id: &str| format!("{base}/flows/{id}");
    for (id, token, status) in [
        ("flow-run", "allowed", StatusCode::BAD_REQUEST),
        ("flow-suite", "allowed", StatusCode::BAD_REQUEST),
        ("flow-free", "allowed", StatusCode::NO_CONTENT),
        ("flow-free", "allowed", StatusCode::NOT_FOUND),
        ("flow-run", "denied", StatusCode::FORBIDDEN),
    ] {
        assert_status(Method::DELETE, &url(id), token, status).await;
    }
}
