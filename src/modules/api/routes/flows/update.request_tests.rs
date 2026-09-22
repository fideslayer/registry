use validify::Validify;

#[test]
fn preserves_source_whitespace_but_normalizes_name() {
    let source = "\n  Verify checkout  \n\n";
    let mut request: super::UpdateFlowRequest = serde_json::from_value(
        serde_json::json!({ "name": " Checkout ", "instructions": source }),
    ).expect("request");
    request.validify().expect("nonblank source");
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
        request.validify().expect("nonblank source");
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
fn rejects_whitespace_only_supplied_strings_with_validify() {
    for (payload, expected_field) in [
        (
            serde_json::json!({ "name": "   ", "instructions": "Verify checkout" }),
            "name",
        ),
        (
            serde_json::json!({ "name": "Checkout", "instructions": "   " }),
            "instructions",
        ),
    ] {
        let mut request = serde_json::from_value::<super::UpdateFlowRequest>(payload)
            .expect("update request deserialization");
        let error = request
            .validify()
            .expect_err("blank supplied values must be rejected");

        assert!(error.to_string().contains(expected_field));
    }
}
