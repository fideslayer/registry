use super::{
    enforcement_off_page_url, home_page_url, no_run_page_url, not_applicable_page_url,
    run_page_url, verdict_page_url, web_app_base,
};

#[test]
fn page_links_use_the_web_routes_and_need_a_base() {
    assert_eq!(
        verdict_page_url(None, "sys-1", "run-1", "acme/web", Some(803), "4b326d5"),
        None
    );
    assert_eq!(
        verdict_page_url(Some("https://app.example.com/"), "sys-1", "run-1", "acme/web", Some(803), "4b326d5"),
        Some("https://app.example.com/systems/sys-1/runs/run-1/verdict?repository=acme/web&pr=803&sha=4b326d5".to_string())
    );
    assert_eq!(
        verdict_page_url(
            Some("https://app.example.com"),
            "sys-1",
            "run-1",
            "acme/web",
            None,
            "4b326d5"
        ),
        Some("https://app.example.com/systems/sys-1/runs/run-1/verdict".to_string())
    );
    assert_eq!(
        not_applicable_page_url(Some("https://app.example.com"), "sys-1", "acme/web", Some(7), "4b326d5"),
        Some("https://app.example.com/systems/sys-1/not-applicable?repository=acme/web&pr=7&sha=4b326d5".to_string())
    );
    assert_eq!(
        enforcement_off_page_url(Some("https://app.example.com"), "sys-1", "acme/web", 803, "4b326d5"),
        Some(
            "https://app.example.com/systems/sys-1/enforcement-off?repository=acme/web&pr=803&sha=4b326d5"
                .to_string()
        )
    );
    assert_eq!(
        no_run_page_url(
            Some("https://app.example.com"),
            "sys-1",
            "acme/web",
            None,
            "4b326d5"
        ),
        Some("https://app.example.com/systems/sys-1/no-run".to_string())
    );
    assert_eq!(
        no_run_page_url(None, "sys-1", "acme/web", Some(7), "4b326d5"),
        None
    );
    assert_eq!(
        no_run_page_url(
            Some("https://app.example.com"),
            "sys-1",
            "acme/web",
            Some(7),
            "4b326d5"
        ),
        Some(
            "https://app.example.com/systems/sys-1/no-run?repository=acme/web&pr=7&sha=4b326d5"
                .to_string()
        )
    );
}
#[test]
fn run_page_url_needs_a_base_and_trims_trailing_slashes() {
    assert_eq!(run_page_url(None, "run-1"), None);
    assert_eq!(run_page_url(Some("  "), "run-1"), None);
    assert_eq!(
        run_page_url(Some("https://app.example.com/"), "run-1"),
        Some("https://app.example.com/runs/run-1".to_string())
    );
}
#[test]
fn home_page_url_needs_a_base_and_trims_trailing_slashes() {
    assert_eq!(home_page_url(None), None);
    assert_eq!(home_page_url(Some("  ")), None);
    assert_eq!(
        home_page_url(Some("https://app.example.com/")),
        Some("https://app.example.com".to_string())
    );
}
#[test]
fn web_app_base_accepts_only_absolute_https_urls() {
    assert_eq!(web_app_base(None), None);
    assert_eq!(web_app_base(Some("  ")), None);
    assert_eq!(
        web_app_base(Some(" https://app.example.com/ ")),
        Some("https://app.example.com/".to_string())
    );
    for invalid in [
        "http://app.example.com",
        "app.example.com",
        "https://",
        "ftp://app.example.com",
    ] {
        assert_eq!(web_app_base(Some(invalid)), None, "{invalid}");
    }
}

#[test]
fn page_links_encode_system_and_run_ids() {
    let base = Some("https://app.example.com");
    assert_eq!(
        verdict_page_url(base, "s/1", "r?2", "acme/web", None, "abc"),
        Some("https://app.example.com/systems/s%2F1/runs/r%3F2/verdict".to_string())
    );
    assert_eq!(
        not_applicable_page_url(base, "s/1", "acme/web", None, "abc"),
        Some("https://app.example.com/systems/s%2F1/not-applicable".to_string())
    );
    assert_eq!(
        enforcement_off_page_url(base, "s#1", "acme/web", 7, "abc"),
        Some("https://app.example.com/systems/s%231/enforcement-off?repository=acme/web&pr=7&sha=abc".to_string())
    );
    assert_eq!(
        no_run_page_url(base, "s/1", "acme/web", None, "abc"),
        Some("https://app.example.com/systems/s%2F1/no-run".to_string())
    );
}

#[test]
fn page_links_encode_query_values() {
    assert_eq!(
        verdict_page_url(
            Some("https://app.example.com"),
            "s",
            "r",
            "a/b&c",
            Some(1),
            "x#y"
        ),
        Some(
            "https://app.example.com/systems/s/runs/r/verdict?repository=a/b%26c&pr=1&sha=x%23y"
                .to_string()
        )
    );
    assert_eq!(
        enforcement_off_page_url(Some("https://app.example.com"), "s", "a/b&c", 1, "x#y"),
        Some(
            "https://app.example.com/systems/s/enforcement-off?repository=a/b%26c&pr=1&sha=x%23y"
                .to_string()
        )
    );
}
