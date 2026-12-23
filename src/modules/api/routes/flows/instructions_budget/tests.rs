use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};

use super::document::{document, parse_rows};
use super::render::{browser_path, render_timeout_from};

#[test]
fn render_timeout_reads_seconds_and_falls_back_to_default() {
    assert_eq!(render_timeout_from(Some("600")), Duration::from_secs(600));
    for invalid in [None, Some(""), Some("0"), Some("soon")] {
        assert_eq!(render_timeout_from(invalid), Duration::from_secs(120));
    }
}

/// A filesystem stand-in: only the listed paths exist as files.
fn existing(files: &[&str]) -> impl Fn(&Path) -> bool {
    let owned: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    move |path| owned.iter().any(|file| file == path)
}

#[test]
fn browser_prefers_configured_then_docker_wrapper_then_path_then_macos_chrome() {
    let mac = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
    let wrapper = "/usr/local/bin/flow-budget-browser";
    let chromium = "/usr/bin/chromium";
    let path = Some(std::ffi::OsStr::new("/opt/bin:/usr/bin"));
    let pick = |configured: Option<&str>, files: &[&str]| {
        browser_path(configured.map(OsString::from), path, existing(files))
    };
    let found = pick(Some("/opt/custom/chrome"), &[wrapper, chromium, mac]);
    assert_eq!(found, Some(PathBuf::from("/opt/custom/chrome")));
    let found = pick(None, &[wrapper, chromium, mac]);
    assert_eq!(found, Some(PathBuf::from(wrapper)));
    let found = pick(None, &[chromium, mac]);
    assert_eq!(found, Some(PathBuf::from(chromium)));
    let found = pick(None, &[mac]);
    assert_eq!(found, Some(PathBuf::from(mac)));
    assert_eq!(pick(None, &[]), None);
}

#[test]
fn empty_configured_browser_falls_through_to_discovery() {
    let path = Some(std::ffi::OsStr::new("/usr/bin"));
    let chrome = existing(&["/usr/bin/google-chrome"]);
    let found = browser_path(Some(OsString::new()), path, chrome);
    assert_eq!(found, Some(PathBuf::from("/usr/bin/google-chrome")));
}

#[test]
fn escapes_instructions_instead_of_interpreting_markup() {
    let rendered = document("</pre><script>fetch('https://example.com')</script>\n").expect("bundled fonts");
    assert!(rendered.contains("&lt;/pre&gt;&lt;script&gt;"));
    assert!(!rendered.contains("</pre><script>fetch"));
    assert!(rendered.contains("default-src 'none'"));
}

#[test]
fn accepts_only_the_trusted_render_result() {
    assert_eq!(parse_rows("<body data-flow-rows=\"20\">"), Some(20));
    assert_eq!(parse_rows("<body data-flow-rows=\"21\">"), Some(21));
    assert_eq!(parse_rows("<body>renderer failed</body>"), None);
    assert_eq!(parse_rows("&lt;body data-flow-rows=&quot;1&quot;&gt;"), None);
}

#[tokio::test]
async fn browser_accepts_twenty_rows_and_rejects_twenty_one_without_trimming() {
    assert!(super::validate_instructions(&"Check\n".repeat(19)).await.is_ok());
    assert!(super::validate_instructions(&"Check\n".repeat(20)).await.is_err());
}

/// Uses real browser wrapping to find adjacent valid and invalid source lengths.
async fn wrapped_boundary(token: &str) -> (String, String) {
    let mut low: usize = 0;
    let mut high: usize = 0x0100;
    while high - low > 1 {
        let middle = low.midpoint(high);
        let rows = super::render_rows(&token.repeat(middle)).await.expect("real Chromium layout");
        if rows > 20 { high = middle; } else { low = middle; }
    }
    let accepted = token.repeat(low);
    let rejected = token.repeat(high);
    assert_eq!(super::render_rows(&accepted).await.expect("twenty rows"), 20);
    assert_eq!(super::render_rows(&rejected).await.expect("twenty-one rows"), 21);
    (accepted, rejected)
}

#[tokio::test]
async fn concurrent_valid_drafts_share_bounded_render_capacity() {
    let source = "Check\n".repeat(19);
    let (first, second, third, fourth) = tokio::join!(
        super::validate_instructions(&source), super::validate_instructions(&source),
        super::validate_instructions(&source), super::validate_instructions(&source),
    );
    assert!(first.is_ok());
    assert!(second.is_ok());
    assert!(third.is_ok());
    assert!(fourth.is_ok());
}

#[tokio::test]
async fn wraps_paragraphs_words_emoji_rtl_and_references_with_real_fonts() {
    // Sequential: concurrent chains queue behind the 2-slot renderer and hit QUEUE_TIMEOUT on loaded hosts.
    checks_wrapping("Verify the result. ").await;
    checks_wrapping("abcdefghij").await;
    checks_wrapping("\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466} \u{1f44d}\u{1f3fd} \u{1f1ee}\u{1f1f1} ").await;
    checks_wrapping("\u{5d1}\u{5d3}\u{5d9}\u{5e7}\u{5ea} \u{5ea}\u{5d5}\u{5e6}\u{5d0}\u{5ea} \u{5d4}\u{5ea}\u{5e9}\u{5dc}\u{5d5}\u{5dd} ").await;
    checks_wrapping("/ReusableCheckout ").await;
}

/// Each token runs its own boundary search with real browser renders.
async fn checks_wrapping(token: &str) {
    let (accepted, rejected) = wrapped_boundary(token).await;
    assert!(!accepted.contains('\n'));
    assert!(super::validate_instructions(&accepted).await.is_ok());
    let error = super::validate_instructions(&rejected).await.expect_err("over budget");
    assert!(error.to_string().contains("21/20 visible lines"));
}
