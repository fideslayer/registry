const CONTEXT_ISSUED_AT: i64 = 1_700_000_000;
const CONTEXT_NOW: i64 = 1_700_000_050;

#[test]
fn v2_context_builds_principal_with_channel_credential_and_client() {
    let headers = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-ok",
        ("mcp", "mcp_oauth", "client-abc.1"),
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("v2 accepted");

    assert_eq!(principal.channel, "mcp");
    assert_eq!(principal.credential_type, "mcp_oauth");
    assert_eq!(principal.client, "client-abc.1");
    assert_eq!(principal.actor, "unverified");
    assert_eq!(principal.subject_name, None);
    assert_eq!(principal.client_name, None);
}

#[test]
fn v2_context_carries_signed_names_decoded_as_display_text() {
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
            ("x-fideslayer-context-client-name", "Claude%20Code"),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("names accepted");

    assert_eq!(
        principal.subject_name.as_deref(),
        Some("\u{5d0}\u{5d5}\u{5e4}\u{5e7} K.")
    );
    assert_eq!(principal.client_name.as_deref(), Some("Claude Code"));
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
fn v2_context_rejects_bad_signature() {
    let mut headers = signed_gateway_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-tamper",
    );
    headers.insert("x-fideslayer-context-channel", "api".parse().unwrap());

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_rejects_missing_channel() {
    let mut headers = signed_gateway_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-no-channel",
    );
    headers.remove("x-fideslayer-context-channel");

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_rejects_missing_client() {
    let mut headers = signed_gateway_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-no-client",
    );
    headers.remove("x-fideslayer-context-client");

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
