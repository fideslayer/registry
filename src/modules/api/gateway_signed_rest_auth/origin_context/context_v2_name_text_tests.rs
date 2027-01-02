#[test]
fn v2_context_rejects_names_that_are_not_encoded_text() {
    // The raw name is part of the signed payload, so only the encoded-text check can reject it.
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-raw-name",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", "Dana K"),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    assert!(verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).is_err());
}

#[test]
fn v2_context_name_drops_bidi_and_zero_width_format_characters() {
    // U+202E bidi override, U+200B zero-width space and U+200D zero-width joiner are not kept.
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-format-name",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", "%E2%80%AEDana%E2%80%8B%20K.%E2%80%8D"),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("name accepted");

    assert_eq!(principal.subject_name.as_deref(), Some("Dana K."));
}

#[test]
fn v2_context_name_is_trimmed_before_the_length_cap() {
    // Leading spaces are not counted against the cap, so the kept name is still one hundred characters.
    let long_name = format!("%20%20%20{}", "x".repeat(120));
    let headers = signed_context(
        GATEWAY_SECRET,
        "v2",
        "gw-user-1",
        "workspace-main",
        CONTEXT_ISSUED_AT,
        "v2-leading-spaces",
        &[
            ("x-fideslayer-context-channel", "ui"),
            ("x-fideslayer-context-credential-type", "session"),
            ("x-fideslayer-context-client", "-"),
            ("x-fideslayer-context-name", long_name.as_str()),
            ("x-fideslayer-context-client-name", ""),
        ],
    );

    let principal =
        verify_gateway_context(&headers, GATEWAY_SECRET, CONTEXT_NOW).expect("name accepted");

    assert_eq!(principal.subject_name, Some("x".repeat(100)));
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
