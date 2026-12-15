use super::super::{
    enforcement_off_page_url, no_run_page_url, not_applicable_page_url, verdict_page_url,
};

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
