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
