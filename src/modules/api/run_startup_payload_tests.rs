use super::*;

#[test]
fn startup_task_includes_report_template_for_agent_answers() {
    let flow = Flow {
        system_id: Some("marketing".to_string()),
        id: "flow-1".to_string(),
        name: "Checkout".to_string(),
        instructions: "Verify checkout".to_string(),
        mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
        report_ids: vec!["report-checkout".to_string()],
        tags: crate::modules::api::tags::Tags::default(),
        created_at: now_iso(),
    };
    let run = Run {
        id: "run-1".to_string(),
        flow_id: "flow-1".to_string(),
        status: RunStatus::Running,
        confidence: None,
        agent_result: None,
        agent_summary: None,
        report: None,
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        review_note: None,
        created_at: now_iso(),
        finished_at: None,
        reviewed_at: None,
        reviewer_kind: None,
        archived_at: None,
        deleted_at: None,
        trigger: RunTrigger::Manual,
        environment: None,
        execution_target: None,
        steps: None,
        evidence_strength: None,
        agent_summary_spans: None,
        usage: None,
    };
    let reports = vec![Report {
        id: "report-checkout".to_string(),
        system_id: "marketing".to_string(),
        name: "Checkout evidence".to_string(),
        description: None,
        template: serde_json::json!({"questions": ["Was checkout successful?"]}),
        created_at: now_iso(),
        updated_at: now_iso(),
        deleted_at: None,
    }];

    let task = startup_task(&flow, &run, &EnvironmentSettings::default(), &reports);

    assert_eq!(
        task["report_templates"],
        serde_json::json!([{
            "id": "report-checkout", "name": "Checkout evidence",
            "template": {"questions": ["Was checkout successful?"]}
        }])
    );
}

#[test]
fn startup_task_never_uses_a_flow_owned_target_url() {
    let flow = flow_for_test();
    let task = startup_task(&flow, &run_for_test(), &EnvironmentSettings::default(), &[]);

    assert_eq!(task["site_url"], serde_json::Value::Null);
    assert_eq!(task["prompt"], flow.instructions);
    assert!(task.get("target_url").is_none());
}
