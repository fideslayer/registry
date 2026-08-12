use super::*;
use crate::modules::api::service::ValidationStatus;

fn validation(run_ids: Vec<String>) -> Validation {
    Validation {
        id: "validation-1".to_string(),
        change_context: serde_json::json!({ "summary": "Checkout" }),
        environment_key: "staging".to_string(),
        flow_ids: vec!["flow-1".to_string()],
        run_ids,
        status: ValidationStatus::Pending,
        synthesis: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
        updated_at: "2026-08-12T00:00:00Z".to_string(),
    }
}

#[test]
fn validation_update_keeps_attached_run_scope_immutable() {
    let error = validation_for_update_request(
        validation(vec!["run-1".to_string()]),
        UpdateValidationRequest {
            change_context: serde_json::json!({ "summary": "Reworded context" }),
            environment_key: "production".to_string(),
            flow_ids: vec!["flow-1".to_string()],
        },
    )
    .expect_err("attached runs must keep their configured scope");

    assert!(matches!(
        error,
        ApiError::BadRequest(message)
            if message == "validation flow_ids and environment_key cannot change after runs are attached"
    ));
}

#[test]
fn validation_update_allows_context_correction_after_runs_attach() {
    let updated = validation_for_update_request(
        validation(vec!["run-1".to_string()]),
        UpdateValidationRequest {
            change_context: serde_json::json!({ "summary": "Corrected context" }),
            environment_key: "staging".to_string(),
            flow_ids: vec!["flow-1".to_string()],
        },
    )
    .expect("context correction is safe");

    assert_eq!(updated.change_context["summary"], "Corrected context");
    assert_eq!(updated.run_ids, vec!["run-1"]);
}
