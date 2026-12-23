use super::*;

#[test]
fn cors_allowed_origins_rejects_wildcard_for_protected_api() {
    let error = parse_cors_allowed_origins_for_test(Some("https://app.fideslayer.com, *"))
        .expect_err("wildcard cors origin denied");

    assert!(error
        .to_string()
        .contains("API_CORS_ALLOWED_ORIGINS cannot include *"));
}

#[test]
fn cors_allowed_origins_are_normalized_to_browser_origin_form() {
    let origins = parse_cors_allowed_origins_for_test(Some(
        "HTTPS://App.Fideslayer.com:443, https://app.fideslayer.com/, http://localhost:5173",
    ))
    .expect("valid origins");

    assert_eq!(
        origins,
        ["https://app.fideslayer.com", "http://localhost:5173"]
    );
}

#[test]
fn cors_allowed_origins_drop_duplicates_after_normalization() {
    let origins = parse_cors_allowed_origins_for_test(Some(
        "https://app.fideslayer.com, HTTPS://APP.fideslayer.com:443/, https://app.fideslayer.com",
    ))
    .expect("valid origins");

    assert_eq!(origins, ["https://app.fideslayer.com"]);
}

#[test]
fn cors_allowed_origins_reject_paths_and_non_http_schemes() {
    for bad in [
        "https://app.fideslayer.com/app",
        "https://app.fideslayer.com/?a=1",
        "https://app.fideslayer.com#x",
        "ftp://app.fideslayer.com",
        "chrome-extension://abcdef",
        "mailto:ops@fideslayer.com",
        "https://",
        "https:app.fideslayer.com",
        "https:///app.fideslayer.com",
        "https://@app.fideslayer.com",
        "https://user:pw@app.fideslayer.com",
        "https://app.fideslayer.com\\@evil.example",
        "https://app.fidesl\tayer.com",
        "https://app.fideslayer .com",
        "https://app%2Efideslayer.com",
        "app.fideslayer.com",
        "https://app.fideslayer.com:99999",
    ] {
        parse_cors_allowed_origins_for_test(Some(bad)).expect_err(bad);
    }
}

#[test]
fn cors_allowed_origins_keep_non_default_ports_ipv6_and_punycode() {
    let origins = parse_cors_allowed_origins_for_test(Some(
        "https://app.fideslayer.com:8443, http://[::1]:5173, \
         https://b\u{fc}cher.example, http://x.example:80",
    ))
    .expect("valid origins");

    assert_eq!(
        origins,
        [
            "https://app.fideslayer.com:8443",
            "http://[::1]:5173",
            "https://xn--bcher-kva.example",
            "http://x.example"
        ]
    );
}
