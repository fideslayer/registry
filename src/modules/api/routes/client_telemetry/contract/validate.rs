use super::{ClientSpan, TelemetryBatch};
use crate::modules::api::service::ApiError;

use super::super::names;

/// Maximum spans in one batch.
const MAX_SPANS: usize = 32;
/// Maximum span duration: one hour.
const MAX_DURATION_MS: u32 = 3_600_000;

/// Decodes a hex id of exactly `N` bytes that is not zero.
pub(crate) fn hex_id<const N: usize>(value: &str) -> Option<[u8; N]> {
    let mut id = [0; N];
    hex::decode_to_slice(value, &mut id).ok()?;
    (id != [0; N]).then_some(id)
}

impl TelemetryBatch {
    /// Refuses the whole batch when one value is outside its bound or list.
    pub(crate) fn validate(&self) -> Result<(), ApiError> {
        if (1..=MAX_SPANS).contains(&self.spans.len()) && self.spans.iter().all(valid_span) {
            Ok(())
        } else {
            Err(ApiError::BadRequest("invalid client telemetry".to_string()))
        }
    }
}

/// Whether every value of one span is accepted.
fn valid_span(span: &ClientSpan) -> bool {
    let attributes = &span.attributes;
    hex_id::<16>(&span.trace_id).is_some()
        && hex_id::<8>(&span.span_id).is_some()
        && span.parent_span_id.as_deref().is_none_or(|id| hex_id::<8>(id).is_some())
        && names::is_span_name(&span.name)
        && span.duration_ms <= MAX_DURATION_MS
        && attributes.method.as_deref().is_none_or(|value| names::METHODS.contains(&value))
        && attributes.status.is_none_or(|value| (100..=599).contains(&value))
        && attributes.route.as_deref().is_none_or(names::is_route)
        && span.error.as_ref().is_none_or(|error| {
            names::ERROR_CODES.contains(&error.code.as_str())
                && names::ERROR_TYPES.contains(&error.kind.as_str())
        })
}
