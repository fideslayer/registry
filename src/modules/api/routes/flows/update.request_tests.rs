#[test]
fn rejects_whitespace_only_supplied_strings_at_json_ingress() {
    for (request, expected_error) in [
        (
            serde_json::json!({ "name": "   ", "skill": "Verify checkout" }),
            "name must not be blank",
        ),
        (
            serde_json::json!({ "name": "Checkout", "skill": "   " }),
            "skill must not be blank",
        ),
    ] {
        let error = serde_json::from_value::<super::UpdateFlowRequest>(request)
            .expect_err("blank update fields must be rejected before the service layer");

        assert!(error.to_string().contains(expected_error));
    }
}
