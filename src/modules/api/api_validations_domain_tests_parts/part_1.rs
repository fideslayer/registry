use super::*;

fn environment(key: &str) -> EnvironmentRef {
    EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", key)
        .expect("environment reference")
}

#[test]
fn validation_status_projects_run_set_for_human_review() {
    let mut passed = stored_run_for_test();
    passed.run.id = "run-pass".to_string();
    passed.run.status = RunStatus::Done;
    passed.run.review_decision = Some(ReviewDecision::Pass);
    let mut blocked = stored_run_for_test();
    blocked.run.id = "run-blocked".to_string();
    blocked.run.status = RunStatus::Blocked;
    blocked.run.blocked_bucket = Some("product_bug".to_string());
    let check = Validation {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "manual", "summary": "Checkout release" }),
        environment: environment("staging"),
        flow_ids: vec!["flow-pass".to_string(), "flow-blocked".to_string()],
        run_ids: vec!["run-pass".to_string(), "run-blocked".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let status = validation_status(&check, &[passed, blocked]);

    assert_eq!(status, ValidationStatus::Blocked);
}

#[test]
fn validation_round_trips_through_storage() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    let check = Validation {
        id: "check-1".to_string(),
        change_context: serde_json::json!({ "kind": "pull_request", "number": 108 }),
        environment: environment("qa"),
        flow_ids: vec!["flow-1".to_string(), "flow-2".to_string()],
        run_ids: vec!["run-1".to_string(), "run-2".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    save_validation_for_test(&mut db, &check).unwrap();
    let loaded = load_validations_for_test(&mut db).unwrap();

    assert_eq!(loaded, vec![check]);
}

#[test]
fn create_validation_request_accepts_attached_run_ids() {
    let request: CreateValidationRequest = serde_json::from_value(serde_json::json!({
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
fn start_validation_runs_request_carries_unified_trigger_intent() {
    let request: StartValidationRunsRequest = serde_json::from_value(serde_json::json!({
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
