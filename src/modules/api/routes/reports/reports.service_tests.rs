use serde_json::json;

use super::{report_for_create_request, CreateReportRequest, UpdateReportRequest};

#[test]
fn report_template_belongs_to_a_system_and_preserves_structured_agent_requirements() {
    let report = report_for_create_request(
        CreateReportRequest {
            system_id: "00000000-0000-0000-0000-000000000001".to_string(),
            name: "OTP dark mode".to_string(),
            description: Some("Verify the login OTP is legible in dark mode.".to_string()),
            template: json!({
                "blocks": [{
                    "id": "otp-dark-mode",
                    "type": "question",
                    "title": "OTP readability",
                    "prompt": "Verify the OTP input and code are readable in dark mode.",
                    "answer_type": "boolean",
                    "required": true
                }],
                "evidence_requirements": ["dark-mode OTP screenshot"]
            }),
        },
        "report-otp-dark".to_string(),
        "2026-08-17T00:00:00Z".to_string(),
    )
    .expect("valid system Report");

    assert_eq!(report.system_id, "00000000-0000-0000-0000-000000000001");
    assert_eq!(report.name, "OTP dark mode");
    assert_eq!(report.template["blocks"][0]["id"], "otp-dark-mode");
    assert_eq!(report.deleted_at, None);
}

#[test]
fn report_update_rejects_blank_name_and_empty_template() {
    let request = UpdateReportRequest {
        name: " ".to_string(),
        description: None,
        template: json!({}),
    };

    let error = super::validate_report_update(&request).expect_err("invalid Report request");
    assert!(error.to_string().contains("name and template are required"));
}
