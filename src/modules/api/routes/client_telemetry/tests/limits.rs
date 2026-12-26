use sha2::{Digest, Sha256};

use super::{Limits, MAX_KEYS};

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

#[test]
fn a_full_table_evicts_a_key_instead_of_refusing_a_new_caller() {
    let limits = Limits::default();
    for index in 0..MAX_KEYS {
        let key: [u8; 32] = Sha256::digest(index.to_string()).into();
        assert!(limits.allow(key, 60));
    }
    assert!(limits.allow([0xff; 32], 60));
}
