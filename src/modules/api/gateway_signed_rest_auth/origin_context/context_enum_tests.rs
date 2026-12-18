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
