use std::time::{SystemTime, UNIX_EPOCH};

use opentelemetry::{global, metrics::Counter};
use sha2::{Digest, Sha256};

use super::{contracts::ClientSpan, forward, limits::Limits};
use crate::{modules::api::service::ApiError, telemetry::web::WebSink};

/// Limits and export sink of one instance.
pub(crate) struct Relay {
    /// Rate limit and daily cap.
    limits: Limits,
    /// Export target; `None` when the operator configured no OTLP endpoint.
    sink: Option<WebSink>,
    /// Counts records the daily cap dropped, built once per instance.
    dropped: Counter<u64>,
}

impl Relay {
    /// A relay that exports to the given sink.
    pub(crate) fn new(sink: Option<WebSink>) -> Self {
        let dropped = global::meter("fideslayer-registry")
            .u64_counter("client_telemetry.dropped_records")
            .build();
        Self { limits: Limits::default(), sink, dropped }
    }

    /// A relay that exports to the operator's OTLP endpoint, if one is set.
    pub(crate) fn from_env() -> Self {
        Self::new(WebSink::from_env())
    }

    /// Counts a request against the token or user it belongs to.
    pub(super) fn check_rate(&self, kind: &str, value: &str) -> Result<(), ApiError> {
        let key = Sha256::digest(format!("{kind}:{value}")).into();
        if self.limits.allow(key, now_secs()) {
            Ok(())
        } else {
            Err(ApiError::TooManyRequests)
        }
    }

    /// Forwards the spans that fit in the day's budget and counts the rest.
    pub(super) fn accept(&self, spans: &[ClientSpan], subject: &str) {
        let admission = self.limits.admit(spans.len(), now_secs());
        let dropped = spans.len() - admission.admitted;
        if dropped > 0 {
            self.dropped.add(u64::try_from(dropped).unwrap_or(u64::MAX), &[]);
        }
        if admission.first_drop {
            tracing::warn!(dropped, "client telemetry daily cap reached; records are dropped");
        }
        for span in spans.iter().take(admission.admitted) {
            forward::forward(self.sink.as_ref(), span, subject);
        }
    }
}

/// Seconds since the epoch.
fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}
