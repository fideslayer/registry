use super::Limits;

#[test]
fn a_key_gets_30_requests_a_minute() {
    let limits = Limits::default();
    for _ in 0..30 {
        assert!(limits.allow([1; 32], 60));
    }
    assert!(!limits.allow([1; 32], 119));
    assert!(limits.allow([2; 32], 119));
    assert!(limits.allow([1; 32], 120));
}

#[test]
fn the_day_stops_at_100000_records_and_reports_the_first_drop() {
    let limits = Limits::default();
    assert_eq!(limits.admit(99_999, 0).admitted, 99_999);

    let first = limits.admit(5, 1);
    assert_eq!((first.admitted, first.first_drop), (1, true));
    let second = limits.admit(5, 2);
    assert_eq!((second.admitted, second.first_drop), (0, false));
    assert_eq!(limits.admit(5, 86_400).admitted, 5);
}
