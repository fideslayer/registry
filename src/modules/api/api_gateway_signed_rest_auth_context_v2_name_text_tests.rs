#[test]
fn v2_context_rejects_names_that_are_not_encoded_text() {
    let mut headers = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-raw-name",
        ("ui", "session", "-"),
    );
    headers.insert("x-fideslayer-context-name", "Dana K".parse().unwrap());

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_name_is_cleaned_and_capped_at_one_hundred_characters() {
    let long_name = format!("Dana%0A%09K.%20{}", "x".repeat(120));
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-long-name",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", long_name.as_str()),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("long name accepted");

    let name = principal.subject_name.expect("name kept");
    assert_eq!(name.chars().count(), 100);
    assert!(name.starts_with("DanaK."));
    assert!(!name.chars().any(char::is_control));
    assert_eq!(principal.client_name, None);
}
