use crate::modules::api::service::{DeploymentEnvironment, Report};

#[test]
fn flow_shared_types_have_nonzero_layouts() {
    assert!(std::mem::size_of::<super::Flow>() > 0);
    assert!(std::mem::size_of::<super::CreateFlowRequest>() > 0);
}

#[test]
fn legacy_flow_goal_deserializes_as_the_flow_skill() {
    let flow: super::Flow = serde_json::from_value(serde_json::json!({
        "id": "flow-1",
        "name": "Checkout",
        "goal": "Complete a purchase.",
        "mermaid_flowchart": "flowchart TD\nStart --> Complete",
        "created_at": "2026-08-17T00:00:00Z"
    }))
    .expect("legacy flow remains readable");

    assert_eq!(flow.skill, "Complete a purchase.");
    assert_eq!(flow.mermaid_flowchart, "flowchart TD\nStart --> Complete");
}

#[test]
fn flow_report_links_reject_missing_and_cross_system_reports() {
    let reports = vec![Report {
        id: "report-system-a".to_string(),
        system_id: "system-a".to_string(),
        name: "Checkout evidence".to_string(),
        description: None,
        template: serde_json::json!({"questions": ["Was checkout successful?"]}),
        created_at: "2026-08-17T00:00:00Z".to_string(),
        updated_at: "2026-08-17T00:00:00Z".to_string(),
        deleted_at: None,
    }];

    assert!(
        super::validate_report_ids(&["missing-report".to_string()], "system-a", &reports).is_err()
    );
    assert!(
        super::validate_report_ids(&["report-system-a".to_string()], "system-b", &reports).is_err()
    );
}

#[test]
fn environment_is_a_prompt_target_and_ignores_legacy_execution_fields() {
    let environment: DeploymentEnvironment = serde_json::from_value(serde_json::json!({
        "reference": {
            "system_id": "00000000-0000-0000-0000-000000000001",
            "key": "local"
        },
        "system_name": "FidesLayer",
        "prompt": "Test the local environment at http://localhost:5173/.",
        "runtime": "docker",
        "site_url": "http://localhost:5173/"
    }))
    .expect("environment prompt contract");

    assert_eq!(
        environment.prompt,
        "Test the local environment at http://localhost:5173/."
    );
    let serialized = serde_json::to_value(environment).expect("environment serialization");
    assert!(serialized.get("runtime").is_none());
    assert!(serialized.get("site_url").is_none());
}
