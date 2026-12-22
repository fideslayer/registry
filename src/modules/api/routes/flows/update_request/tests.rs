#[test]
fn preserves_source_whitespace_but_normalizes_name() {
    let source = "\n  Verify checkout  \n\n";
    let mut request: super::UpdateFlowRequest = serde_json::from_value(
        serde_json::json!({ "name": " Checkout ", "instructions": source }),
    ).expect("request");
    request.validate().expect("nonblank source");
    assert_eq!(request.name.as_deref(), Some("Checkout"));
    assert_eq!(request.instructions.as_deref(), Some(source));
}

#[tokio::test]
async fn request_validation_preserves_trailing_blank_for_browser_budget() {
    use crate::modules::api::service::flows_route_service::instructions_budget::validate_instructions;
    let accepted = vec!["Check"; 20].join("\n");
    for (source, expected_rows) in [(accepted.clone(), 20), (format!("{accepted}\n"), 21)] {
        let mut request: super::UpdateFlowRequest = serde_json::from_value(
            serde_json::json!({ "instructions": source }),
        ).expect("request");
        request.validate().expect("nonblank source");
        let original = request.instructions.expect("instructions");
        assert_eq!(original, source);
        let result = validate_instructions(&original).await;
        if expected_rows == 20 {
            result.expect("20 original rows accepted");
        } else {
            assert!(result.expect_err("trailing blank is row 21").to_string().contains("21/20 visible lines"));
        }
    }
}

#[test]
fn rejects_whitespace_only_supplied_strings() {
    // Pins the wording and param order of the 400 text clients received before validify was removed.
    let name_length = "Validation error: { code: length location: /name, field: name, message: , params: {\"min\": Number(1), \"actual\": Number(0)} }\n";
    let instructions_length = "Validation error: { code: length location: /instructions, field: instructions, message: , params: {\"min\": Number(1), \"actual\": Number(0)} }\n";
    let instructions_required = "Validation error: { code: required location: /instructions, field: instructions, message: , params: {} }\n";
    for (payload, expected) in [
        (
            serde_json::json!({ "name": "   ", "instructions": "Verify checkout" }),
            name_length.to_string(),
        ),
        (
            serde_json::json!({ "name": "", "instructions": "Verify checkout" }),
            name_length.to_string(),
        ),
        (
            serde_json::json!({ "name": "Checkout", "instructions": "   " }),
            instructions_required.to_string(),
        ),
        (
            serde_json::json!({ "name": "Checkout", "instructions": "" }),
            format!("{instructions_length}{instructions_required}"),
        ),
        (
            serde_json::json!({ "name": "  ", "instructions": " " }),
            format!("{name_length}{instructions_required}"),
        ),
    ] {
        let mut request = serde_json::from_value::<super::UpdateFlowRequest>(payload)
            .expect("update request deserialization");
        let error = request
            .validate()
            .expect_err("blank supplied values must be rejected");

        assert_eq!(error, expected);
    }
}
