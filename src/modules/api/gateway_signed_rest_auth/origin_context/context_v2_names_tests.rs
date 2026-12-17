#[test]
fn v2_context_carries_the_decoded_person_name_and_a_fixed_client_label() {
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-names",
        &[
            ("x-fideslayer-context-channel", "mcp"),
            ("x-fideslayer-context-credential-type", "mcp_oauth"),
            ("x-fideslayer-context-client", "client-abc"),
            ("x-fideslayer-context-name", "%D7%90%D7%95%D7%A4%D7%A7%20K."),
            ("x-fideslayer-context-client-name", "FidesLayer"),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("names accepted");

    assert_eq!(
        principal.subject_name.as_deref(),
        Some("\u{5d0}\u{5d5}\u{5e4}\u{5e7} K.")
    );
    // A client that registered itself as "FidesLayer" is still shown as the fixed label.
    assert_eq!(
        principal.client_name.as_deref(),
        Some("Third-party MCP client")
    );
}

#[test]
fn v2_context_rejects_names_added_after_signing() {
    let mut headers = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-added-name",
        ("ui", "session", "-"),
    );
    headers.insert("x-fideslayer-context-name", "Mallory".parse().unwrap());

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_rejects_names_stripped_after_signing() {
    let mut headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-stripped-name",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", "Dana"),
            ("x-fideslayer-context-client-name", ""),
        ],
    );
    headers.remove("x-fideslayer-context-name");

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

