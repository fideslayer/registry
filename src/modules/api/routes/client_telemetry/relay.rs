use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use opentelemetry::{global, metrics::Counter};
use sha2::{Digest, Sha256};

use super::{
    contracts::ClientSpan,
    forward,
    limits::{Limits, PER_MINUTE},
};
use crate::{
    modules::api::service::{ApiError, RateLimit},
    telemetry::{guard::web_sink, web::WebSink},
};

/// Length of the rate limit window.
const SECS_PER_MINUTE: u64 = 60;

/// Limits and export sink of one instance.
pub(crate) struct Relay {
    /// Rate limit and daily cap.
    limits: Limits,
    /// Export target; `None` when the operator configured no OTLP endpoint.
    sink: Option<Arc<WebSink>>,
    /// Counts records the daily cap dropped, built once per instance.
    dropped: Counter<u64>,
}

impl Relay {
    /// A relay that exports to the given sink.
    pub(crate) fn new(sink: Option<Arc<WebSink>>) -> Self {
        let dropped = global::meter("fideslayer-registry")
            .u64_counter("client_telemetry.dropped_records")
            .build();
        Self { limits: Limits::default(), sink, dropped }
    }

    /// A relay that exports to the operator's OTLP endpoint, if one is set.
    pub(crate) fn from_env() -> Self {
        Self::new(web_sink())
    }

    /// Counts a request against the token or user it belongs to.
    pub(super) fn check_rate(&self, caller: &'static str, value: &str) -> Result<(), ApiError> {
        let key = Sha256::digest(format!("{caller}:{value}")).into();
        let now = now_secs();
        if self.limits.allow(key, now) {
            Ok(())
        } else {
            Err(ApiError::TooManyRequests(RateLimit {
                caller,
                per_minute: PER_MINUTE,
                retry_after_secs: SECS_PER_MINUTE.saturating_sub(now.rem_euclid(SECS_PER_MINUTE)),
            }))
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
            forward::forward(self.sink.as_deref(), span, subject);
        }
    }
}

/// Seconds since the epoch.
fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}
