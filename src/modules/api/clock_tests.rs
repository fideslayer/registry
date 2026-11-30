use super::{now_rfc3339, now_unix};

#[test]
fn now_rfc3339_is_utc_and_parses_back() {
    let text = now_rfc3339();
    assert!(text.ends_with("+00:00"), "{text}");
    let parsed: jiff::Timestamp = text.parse().expect("RFC 3339 timestamp");
    assert!((parsed.as_second() - now_unix()).abs() <= 5);
}
