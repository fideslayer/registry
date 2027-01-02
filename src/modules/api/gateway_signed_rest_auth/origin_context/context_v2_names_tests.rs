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

#[test]
fn v1_context_ignores_name_headers() {
    let mut headers = signed_gateway_v1_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v1-names",
    );
    headers.insert("x-fideslayer-context-name", "Mallory".parse().unwrap());
    headers.insert(
        "x-fideslayer-context-client-name",
        "FidesLayer".parse().unwrap(),
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("v1 accepted");

    assert_eq!(principal.subject_name, None);
    assert_eq!(principal.client_name, None);
}

#[test]
fn v2_context_rejects_a_name_header_that_is_not_utf8_bytes() {
    let mut headers = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-byte-name",
        ("ui", "session", "-"),
    );
    headers.insert(
        "x-fideslayer-context-name",
        axum::http::HeaderValue::from_bytes(b"Dana\xff").expect("header bytes"),
    );

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_drops_a_percent_encoded_name_that_is_not_utf8() {
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-utf8-name",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", "Dana%FF"),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("name accepted");

    assert_eq!(principal.subject_name, None);
}

#[test]
fn v2_context_client_label_is_only_for_a_third_party_mcp_client() {
    for (channel, credential_type) in [("ui", "session"), ("api", "api_token")] {
        let headers = signed_context(
            GATEWAY_SECRET,
            "v2",
            "gw-user-1",
            "workspace-main",
            CONTEXT_ISSUED_AT,
            "v2-label-scope",
            &[
                ("x-fideslayer-context-channel", channel),
                ("x-fideslayer-context-credential-type", credential_type),
                ("x-fideslayer-context-client", "client-abc"),
                ("x-fideslayer-context-name", ""),
                ("x-fideslayer-context-client-name", "FidesLayer"),
            ],
        );

        let principal = verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW)
            .expect("client name accepted");

        assert_eq!(principal.client_name, None, "{channel}/{credential_type}");
    }
}

#[test]
fn v2_context_client_label_needs_a_client_name() {
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-empty-client-name",
        &[
            ("x-fideslayer-context-channel", "mcp"),
            ("x-fideslayer-context-credential-type", "mcp_oauth"),
            ("x-fideslayer-context-client", "client-abc"),
            ("x-fideslayer-context-name", ""),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("accepted");

    assert_eq!(principal.client_name, None);
}

#[test]
fn v2_context_client_label_is_kept_when_the_client_name_does_not_decode() {
    // "%01" decodes to a control character only, so no display text is left.
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-undecoded-client-name",
        &[
            ("x-fideslayer-context-channel", "mcp"),
            ("x-fideslayer-context-credential-type", "mcp_oauth"),
            ("x-fideslayer-context-client", "client-abc"),
            ("x-fideslayer-context-name", ""),
            ("x-fideslayer-context-client-name", "%01"),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("accepted");

    assert_eq!(
        principal.client_name.as_deref(),
        Some("Third-party MCP client")
    );
}
