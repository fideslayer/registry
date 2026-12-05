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
fn v2_context_rejects_unknown_enum_values() {
    let bad_channel = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-bad-channel",
        ("sms", "session", "-"),
    );
    let bad_credential = signed_gateway_v2_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-bad-credential",
        ("ui", "password", "-"),
    );

    assert!(verify_gateway_context(&bad_channel, GATEWAY_SECRET, CONTEXT_NOW).is_err());
    assert!(verify_gateway_context(&bad_credential, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v1_context_stays_valid_with_unknown_facts() {
    let headers = signed_gateway_v1_headers(
        GATEWAY_SECRET,
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v1-ok",
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("v1 accepted");

    assert_eq!(principal.channel, "unknown");
    assert_eq!(principal.credential_type, "unknown");
    assert_eq!(principal.client, "-");
    assert_eq!(principal.actor, "unverified");
}
