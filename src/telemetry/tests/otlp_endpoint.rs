use std::ffi::OsString;

use crate::telemetry::otlp::otlp_endpoint_configured;

#[test]
fn enables_otlp_for_a_non_empty_standard_endpoint() {
    assert!(otlp_endpoint_configured([
        None,
        Some(OsString::from("http://collector:4318/v1/traces")),
    ]));
}

#[test]
fn keeps_otlp_disabled_without_a_configured_endpoint() {
    assert!(!otlp_endpoint_configured([None, Some(OsString::new())]));
}
