use super::{enforcement_off_page_url, no_run_page_url, not_applicable_page_url, verdict_page_url};

#[test]
fn page_links_use_the_web_routes_and_need_a_base() {
    assert_eq!(
        verdict_page_url(None, "sys-1", "run-1", "acme/web", Some(803), "4b326d5"),
        None
    );
    assert_eq!(
        verdict_page_url(
            Some("https://app.example.com/"),
            "sys-1",
            "run-1",
            "acme/web",
            Some(803),
            "4b326d5"
        ),
        Some(
            "https://app.example.com/systems/sys-1/runs/run-1/verdict".to_string()
                + "?repository=acme/web&pr=803&sha=4b326d5"
        )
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
        not_applicable_page_url(
            Some("https://app.example.com"),
            "sys-1",
            "acme/web",
            Some(7),
            "4b326d5"
        ),
        Some(
            "https://app.example.com/systems/sys-1/not-applicable".to_string()
                + "?repository=acme/web&pr=7&sha=4b326d5"
        )
    );
    assert_eq!(
        enforcement_off_page_url(
            Some("https://app.example.com"),
            "sys-1",
            "acme/web",
            803,
            "4b326d5"
        ),
        Some(
            "https://app.example.com/systems/sys-1/enforcement-off".to_string()
                + "?repository=acme/web&pr=803&sha=4b326d5"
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
