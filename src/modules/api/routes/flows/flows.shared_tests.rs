use crate::modules::api::service::{DeploymentEnvironment, Report};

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
fn report_directives_resolve_trimmed_names_to_stable_same_system_ids() {
    let reports = vec![
        Report {
            id: "report-checkout".to_string(),
            system_id: "system-a".to_string(),
            name: "Checkout evidence".to_string(),
            description: None,
            template: serde_json::json!({"questions": ["Was checkout successful?"]}),
            created_at: "2026-08-17T00:00:00Z".to_string(),
            updated_at: "2026-08-17T00:00:00Z".to_string(),
            deleted_at: None,
        },
        Report {
            id: "report-other-system".to_string(),
            system_id: "system-b".to_string(),
            name: "Checkout evidence".to_string(),
            description: None,
            template: serde_json::json!({"questions": ["Was checkout successful?"]}),
            created_at: "2026-08-17T00:00:00Z".to_string(),
            updated_at: "2026-08-17T00:00:00Z".to_string(),
            deleted_at: None,
        },
    ];

    let ids = super::resolve_report_directives(
        "Verify checkout.\n/report:  Checkout evidence  ",
        "system-a",
        &reports,
    )
    .expect("report directive should resolve in the Flow System");

    assert_eq!(ids, vec!["report-checkout"]);
}

#[test]
fn report_directives_reject_empty_missing_and_ambiguous_names() {
    let reports = vec![
        Report {
            id: "report-one".to_string(),
            system_id: "system-a".to_string(),
            name: "Duplicate".to_string(),
            description: None,
            template: serde_json::json!({}),
            created_at: "2026-08-17T00:00:00Z".to_string(),
            updated_at: "2026-08-17T00:00:00Z".to_string(),
            deleted_at: None,
        },
        Report {
            id: "report-two".to_string(),
            system_id: "system-a".to_string(),
            name: "Duplicate".to_string(),
            description: None,
            template: serde_json::json!({}),
            created_at: "2026-08-17T00:00:00Z".to_string(),
            updated_at: "2026-08-17T00:00:00Z".to_string(),
            deleted_at: None,
        },
    ];

    for skill in ["/report:", "/report: Missing", "/report: Duplicate"] {
        assert!(super::resolve_report_directives(skill, "system-a", &reports).is_err());
    }
}

#[test]
fn environment_is_a_prompt_target_and_ignores_legacy_execution_fields() {
    let environment: DeploymentEnvironment = serde_json::from_value(serde_json::json!({
        "reference": { "system_id": "00000000-0000-0000-0000-000000000001", "key": "local" },
        "system_name": "FidesLayer", "prompt": "Test the local environment at http://localhost:5173/.",
        "runtime": "docker", "site_url": "http://localhost:5173/"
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
