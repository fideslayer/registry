use super::*;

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
        environment_key: "staging".to_string(),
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
        environment_key: "qa".to_string(),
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
        "environment_key": "staging",
        "flow_ids": ["flow-1", "flow-2"],
        "run_ids": ["run-1", "run-2"]
    }))
    .unwrap();

    assert_eq!(request.run_ids, vec!["run-1", "run-2"]);
}

#[test]
fn start_validation_runs_request_carries_unified_trigger_intent() {
    let request: StartValidationRunsRequest = serde_json::from_value(serde_json::json!({
        "change_context": { "kind": "branch", "reference": "feat/manual-run" },
        "environment_key": "staging",
        "flow_ids": ["flow-1", "flow-2"]
    }))
    .unwrap();

    assert_eq!(request.environment_key, "staging");
    assert_eq!(request.flow_ids, vec!["flow-1", "flow-2"]);
    assert_eq!(request.change_context["kind"], "branch");
}

#[test]
fn unified_run_trigger_requires_environment_url_and_prompt() {
    let mut settings = EnvironmentSettings::default();
    settings.environments.insert(
        "staging".to_string(),
        FlowEnvironment {
            system_id: None,
            system_name: Some("marketing".to_string()),
            site_url: Some("https://preview.example.com".to_string()),
            initial_prompt: "Run against staging.".to_string(),
            runtime: EnvironmentRuntime::Kubernetes,
            access_policy: None,
        },
    );

    validate_selected_environment_for_test(&settings, "staging").unwrap();
    settings.environments.get_mut("staging").unwrap().site_url = None;

    let err = validate_selected_environment_for_test(&settings, "staging").unwrap_err();

    assert!(err.to_string().contains("missing site_url"));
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
        environment_key: "staging".to_string(),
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
        system_id: Some("marketing".to_string()),
        id: "flow-checkout".to_string(),
        name: "Checkout smoke".to_string(),
        site_url: "https://preview.example.com".to_string(),
        environments: std::collections::BTreeMap::default(),
        goal: "Complete checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: Some(serde_json::json!({
            "evidence_requirements": ["receipt screenshot", "payment trace"]
        })),
        agent_count: None,
        agent_roles: None,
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
        environment_key: "staging".to_string(),
        flow_ids: vec!["flow-checkout".to_string()],
        run_ids: vec!["run-checkout".to_string()],
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let synthesis = validation_synthesis(&check, &[run], &[flow]).unwrap();

    assert_eq!(synthesis.evidence_matrix.len(), 2);
    assert!(synthesis.evidence_matrix.iter().any(|row| {
        row.flow_id == "flow-checkout"
            && row.requirement == "receipt screenshot"
            && row.status == EvidenceRequirementStatus::Satisfied
            && row.evidence_refs == vec!["screenshot:receipt".to_string()]
    }));
    assert!(synthesis.evidence_matrix.iter().any(|row| {
        row.requirement == "payment trace"
            && row.status == EvidenceRequirementStatus::Missing
            && row.evidence_refs.is_empty()
    }));
}
