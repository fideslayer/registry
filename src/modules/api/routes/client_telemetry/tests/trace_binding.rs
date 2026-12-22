use opentelemetry::TraceId;
use serde_json::json;
use sha2::{Digest, Sha256};

use super::support::{span, start};

/// The trace id the relay must use for a subject and the test span.
fn bound(subject: &str) -> TraceId {
    let browser = hex::decode("0123456789abcdef0123456789abcdef").expect("hex");
    let digest = Sha256::new()
        .chain_update(subject)
        .chain_update([0])
        .chain_update(browser)
        .finalize();
    TraceId::from_bytes(digest[..16].try_into().expect("16 bytes"))
}

#[tokio::test]
async fn the_trace_id_is_bound_to_the_caller() {
    let relay = start().await;
    let body = json!({"spans": [span()]});
    relay.post("test-token", &body).await;
    relay.post("test-other", &body).await;

    let spans = relay.exported();
    assert_eq!(
        spans[0].span_context.trace_id(),
        bound("auth0|private-subject")
    );
    assert_eq!(spans[1].span_context.trace_id(), bound("auth0|other"));
    assert_eq!(
        spans[0].span_context.span_id().to_string(),
        "0123456789abcdef"
    );
    assert_eq!(spans[0].parent_span_id.to_string(), "fedcba9876543210");
    assert!(spans[0].span_context.is_sampled());
    assert!(spans[0]
        .attributes
        .iter()
        .any(|item| item.key.as_str() == "client.trace_id"
            && item.value.as_str() == "0123456789abcdef0123456789abcdef"));
}
