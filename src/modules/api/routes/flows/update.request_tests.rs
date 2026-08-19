use validify::Validify;

#[test]
fn rejects_whitespace_only_supplied_strings_with_validify() {
    for (payload, expected_field) in [
        (
            serde_json::json!({ "name": "   ", "skill": "Verify checkout" }),
            "name",
        ),
        (
            serde_json::json!({ "name": "Checkout", "skill": "   " }),
            "skill",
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
