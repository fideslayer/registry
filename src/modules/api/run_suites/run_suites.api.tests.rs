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
async fn run_suites_list_filters_by_run_id() {
    let (state, base) = super::system_delete_test_support::fixture().await;
    let suite = |id: &str, run_ids: &[&str]| RunSuite {
        id: id.to_string(),
        change_context: serde_json::json!({}),
        environment: environment(),
        flow_ids: Vec::new(),
        run_ids: run_ids.iter().map(ToString::to_string).collect(),
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };
    state
        .with_db(|db| {
            save_run_suite(db, &suite("suite-a", &["run-1", "run-2"]))?;
            save_run_suite(db, &suite("suite-b", &["run-3"]))
        })
        .unwrap();
    let ids = |query: &'static str| {
        let url = format!("{base}/run-suites{query}");
        async move {
            let body: Vec<Value> =
                super::system_delete_assertions::request(reqwest::Method::GET, &url, "allowed")
                    .await
                    .json()
                    .await
                    .unwrap();
            body.iter()
                .map(|item| item["id"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        }
    };

    assert_eq!(ids("?run_id=run-2").await, ["suite-a"]);
    assert_eq!(ids("?run_id=run-missing").await.len(), 0);
    assert_eq!(ids("").await.len(), 2);
}

#[path = "domain/run_suites.flow_delete_references.tests.rs"]
mod flow_delete_references_tests;
#[path = "../routes/flows/evidence_requirements/tests.rs"]
mod flow_evidence_requirements_tests;
#[path = "../routes/runs/run_plan_tests/runs.plan_service_tests.rs"]
mod run_plan_service_tests;
