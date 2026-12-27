use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
};

use super::{now_secs, Relay};
use super::super::contracts::TelemetryBatch;

const BATCH: &[u8] = br#"{"spans":[{"traceId":"0123456789abcdef0123456789abcdef",
"spanId":"0123456789abcdef","name":"GET","startTimeUnixMs":1,"durationMs":5}]}"#;

#[test]
fn a_batch_that_the_daily_cap_drops_whole_is_refused() {
    let relay = Relay::new(None);
    let batch = TelemetryBatch::read(BATCH).expect("batch");
    assert!(relay.accept(&batch.spans, "user").is_ok());
    relay.limits.admit(100_000, now_secs());
    let error = relay.accept(&batch.spans, "user").expect_err("cap reached");
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.headers().contains_key(header::RETRY_AFTER));
}
