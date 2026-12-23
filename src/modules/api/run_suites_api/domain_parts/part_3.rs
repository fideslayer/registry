#[test]
fn run_suite_synthesis_projects_evidence_requirements_matrix() {
    let flow = Flow {
        system_id: Some("00000000-0000-0000-0000-000000000001".to_string()),
        id: "flow-checkout".to_string(),
        name: "Checkout smoke".to_string(),
        instructions: "Complete checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: Vec::new(),
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    };
    let mut run = stored_run_for_test();
    run.run.id = "run-checkout".to_string();
    run.run.flow_id = "flow-checkout".to_string();
    run.run.status = RunStatus::Done;
    run.run.report_answers = Some(serde_json::json!({
        "receipt": { "value": true, "evidence_refs": ["screenshot:receipt"] }
    }));
    let check = RunSuite {
        id: "check-evidence".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout release" }),
        environment: environment("staging"),
        flow_ids: vec!["flow-checkout".to_string()],
        run_ids: vec!["run-checkout".to_string()],
        status: RunSuiteStatus::Running,
        synthesis: None,
        created_at: now_iso(),
        updated_at: now_iso(),
    };

    let synthesis = run_suite_synthesis(&check, &[run], &[flow]).unwrap();

    assert_eq!(synthesis.evidence_matrix.len(), 0);
}
