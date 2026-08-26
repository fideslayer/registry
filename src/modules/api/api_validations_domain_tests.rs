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

#[test]
fn unified_run_trigger_requires_environment_prompt() {
    let mut settings = EnvironmentSettings::default();
    settings.environments.push(DeploymentEnvironment {
        reference: EnvironmentRef::parse("00000000-0000-0000-0000-000000000001", "staging")
            .expect("environment reference"),
        system_name: Some("marketing".to_string()),
        prompt: "Run against staging.".to_string(),
    });

    validate_selected_environment_for_test(&settings, &environment("staging")).unwrap();
    settings
        .environments
        .iter_mut()
        .find(|environment| environment.reference.key().as_str() == "staging")
        .expect("staging environment")
        .prompt
        .clear();

    let err =
        validate_selected_environment_for_test(&settings, &environment("staging")).unwrap_err();

    assert!(err.to_string().contains("missing prompt"));
}
#[test]
fn validation_synthesis_prepares_suite_report_from_run_reports() {
    let mut checkout = stored_run_for_test();
    checkout.run.id = "run-checkout".to_string();
    checkout.run.flow_id = "flow-checkout".to_string();
    checkout.run.status = RunStatus::Done;
    checkout.run.confidence = Some(0.8);
    checkout.run.agent_summary = Some("Checkout flow completed with payment evidence.".to_string());
    checkout.run.report = Some("Checkout report captured receipt screenshots.".to_string());

    let mut account = stored_run_for_test();
    account.run.id = "run-account".to_string();
    account.run.flow_id = "flow-account".to_string();
    account.run.status = RunStatus::Blocked;
    account.run.blocked_bucket = Some("missing_evidence".to_string());
    account.run.agent_summary =
        Some("Account settings flow is blocked by missing audit evidence.".to_string());

    let check = Validation {
        id: "check-synthesis".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout release" }),
        environment: environment("staging"),
        flow_ids: vec!["flow-checkout".to_string(), "flow-account".to_string()],
        run_ids: vec!["run-checkout".to_string(), "run-account".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let synthesis = validation_synthesis(&check, &[checkout, account], &[]).unwrap();

    assert_eq!(synthesis.run_report_count, 2);
    assert_eq!(synthesis.flow_count, 2);
    assert!(synthesis.summary.contains("2 Flow Run reports"));
    assert!(synthesis
        .conclusions
        .iter()
        .any(|item| item.contains("Checkout flow completed")));
    assert!(synthesis
        .blockers
        .iter()
        .any(|item| item.contains("missing evidence")));
    assert!(synthesis
        .open_questions
        .iter()
        .any(|item| item.contains("run-account")));
}

#[test]
fn validation_synthesis_projects_evidence_requirements_matrix() {
    let flow = Flow {
        system_id: Some("00000000-0000-0000-0000-000000000001".to_string()),
        id: "flow-checkout".to_string(),
        name: "Checkout smoke".to_string(),
        skill: "Complete checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        manual_report_ids: Vec::new(),
        report_snapshots: Vec::new(),
        root_id: String::new(),
        version: 1,
        supersedes_id: None,
        is_active: true,
        created_at: now_iso(),
    };
    let mut run = stored_run_for_test();
    run.run.id = "run-checkout".to_string();
    run.run.flow_id = "flow-checkout".to_string();
    run.run.status = RunStatus::Done;
    run.run.report_answers = Some(serde_json::json!({
        "receipt": { "value": true, "evidence_refs": ["screenshot:receipt"] }
    }));
    let check = Validation {
        id: "check-evidence".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout release" }),
        environment: environment("staging"),
        flow_ids: vec!["flow-checkout".to_string()],
        run_ids: vec!["run-checkout".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let synthesis = validation_synthesis(&check, &[run], &[flow]).unwrap();

    assert!(synthesis.evidence_matrix.is_empty());
}
