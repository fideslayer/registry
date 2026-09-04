use super::*;

fn environment(key: &str) -> EnvironmentRef {
    EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", key)
        .expect("environment reference")
}

#[test]
fn run_suite_status_projects_run_set_for_human_review() {
    let mut passed = stored_run_for_test();
    passed.run.id = "run-pass".to_string();
    passed.run.status = RunStatus::Done;
    passed.run.review_decision = Some(ReviewDecision::Pass);
    let mut blocked = stored_run_for_test();
    blocked.run.id = "run-blocked".to_string();
    blocked.run.status = RunStatus::Blocked;
    blocked.run.blocked_bucket = Some("product_bug".to_string());
    let check = RunSuite {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "manual", "summary": "Checkout release" }),
        environment: environment("staging"),
        flow_ids: vec!["flow-pass".to_string(), "flow-blocked".to_string()],
        run_ids: vec!["run-pass".to_string(), "run-blocked".to_string()],
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let status = run_suite_status(&check, &[passed, blocked]);

    assert_eq!(status, RunSuiteStatus::Blocked);
}

#[test]
fn run_suite_round_trips_through_storage() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let check = RunSuite {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "pull_request", "number": 108 }),
        environment: environment("qa"),
        flow_ids: vec!["flow-1".to_string(), "flow-2".to_string()],
        run_ids: vec!["run-1".to_string(), "run-2".to_string()],
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    save_run_suite_for_test(&mut db, &check).unwrap();
    let loaded = load_run_suites_for_test(&mut db).unwrap();

    assert_eq!(loaded, vec![check]);
}

#[test]
fn create_run_suite_request_accepts_attached_run_ids() {
    let request: CreateRunSuiteRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "summary": "Checkout report" },
        "environment": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        },
        "flow_ids": ["flow-1", "flow-2"],
        "run_ids": ["run-1", "run-2"]
    }))
    .unwrap();

    assert_eq!(request.run_ids, vec!["run-1", "run-2"]);
    assert_eq!(request.environment, environment("staging"));
}

#[test]
fn start_run_suite_runs_request_carries_unified_trigger_intent() {
    let request: StartRunSuiteRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "kind": "branch", "reference": "feat/manual-run" },
        "environment": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "staging"
        },
        "flow_ids": ["flow-1", "flow-2"]
    }))
    .unwrap();

    assert_eq!(request.environment, environment("staging"));
    assert_eq!(request.flow_ids, vec!["flow-1", "flow-2"]);
    assert_eq!(request.change_context["kind"], "branch");
}
