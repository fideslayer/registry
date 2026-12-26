use super::{format_rfc3339, now_rfc3339, now_unix};

#[test]
fn now_rfc3339_is_utc_and_parses_back() {
    let text = now_rfc3339();
    assert!(text.ends_with("+00:00"), "{text}");
    let parsed: jiff::Timestamp = text.parse().expect("RFC 3339 timestamp");
    assert!((parsed.as_second() - now_unix()).abs() <= 5);
}

#[test]
fn format_rfc3339_matches_chrono_fraction_rules() {
    let at = |nanos| jiff::Timestamp::new(1_700_000_000, nanos).expect("valid timestamp");
    assert_eq!(format_rfc3339(at(0)), "2023-11-14T22:13:20+00:00");
    assert_eq!(
        format_rfc3339(at(123_000_000)),
        "2023-11-14T22:13:20.123+00:00"
    );
    assert_eq!(
        format_rfc3339(at(123_456_000)),
        "2023-11-14T22:13:20.123456+00:00"
    );
    assert_eq!(
        format_rfc3339(at(123_456_789)),
        "2023-11-14T22:13:20.123456789+00:00"
    );
}

#[test]
fn format_rfc3339_picks_the_shortest_exact_fraction_width() {
    let at = |nanos| jiff::Timestamp::new(1_700_000_000, nanos).expect("valid timestamp");
    assert_eq!(
        format_rfc3339(at(1_000_000)),
        "2023-11-14T22:13:20.001+00:00"
    );
    assert_eq!(
        format_rfc3339(at(123_400_000)),
        "2023-11-14T22:13:20.123400+00:00"
    );
    assert_eq!(
        format_rfc3339(at(1_000)),
        "2023-11-14T22:13:20.000001+00:00"
    );
    assert_eq!(format_rfc3339(at(1)), "2023-11-14T22:13:20.000000001+00:00");
    assert_eq!(
        format_rfc3339(at(999_999_999)),
        "2023-11-14T22:13:20.999999999+00:00"
    );
}

#[test]
fn format_rfc3339_keeps_fraction_positive_before_epoch() {
    let at = |secs, nanos| jiff::Timestamp::new(secs, nanos).expect("valid timestamp");
    assert_eq!(
        format_rfc3339(at(-2, -500_000_000)),
        "1969-12-31T23:59:57.500+00:00"
    );
    assert_eq!(
        format_rfc3339(at(-1, -500_000_000)),
        "1969-12-31T23:59:58.500+00:00"
    );
}
