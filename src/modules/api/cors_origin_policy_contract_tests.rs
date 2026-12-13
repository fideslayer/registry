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
        [
            "https://app.fideslayer.com",
            "https://app.fideslayer.com",
            "http://localhost:5173"
        ]
    );
}

#[test]
fn cors_allowed_origins_reject_paths_and_non_http_schemes() {
    for bad in [
        "https://app.fideslayer.com/app",
        "ftp://app.fideslayer.com",
        "https://",
    ] {
        parse_cors_allowed_origins_for_test(Some(bad)).expect_err(bad);
    }
}
