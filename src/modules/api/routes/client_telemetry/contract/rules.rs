use super::{super::super::names, hex_id, ClientSpan};

/// Maximum span duration: one hour.
const MAX_DURATION_MS: u32 = 3_600_000;

/// The first value of one span that is not accepted, as its field and rule.
pub(super) fn check(span: &ClientSpan) -> Result<(), (&'static str, &'static str)> {
    let attributes = &span.attributes;
    let error = span.error.as_ref();
    let rules = [
        (
            hex_id::<16>(&span.trace_id).is_some(),
            "traceId",
            "must be 32 hex characters, not all zero",
        ),
        (
            hex_id::<8>(&span.span_id).is_some(),
            "spanId",
            "must be 16 hex characters, not all zero",
        ),
        (
            span.parent_span_id.as_deref().is_none_or(|id| hex_id::<8>(id).is_some()),
            "parentSpanId",
            "must be 16 hex characters, not all zero",
        ),
        (names::is_span_name(&span.name), "name", "is not an accepted span name"),
        (span.duration_ms <= MAX_DURATION_MS, "durationMs", "must be at most 3600000"),
        (
            attributes.method.as_deref().is_none_or(|value| names::METHODS.contains(&value)),
            "attributes.http.request.method",
            "is not an accepted HTTP method",
        ),
        (
            attributes.status.is_none_or(|value| (100..=599).contains(&value)),
            "attributes.http.response.status_code",
            "must be 100 to 599",
        ),
        (
            attributes.route.as_deref().is_none_or(names::is_route),
            "attributes.http.route",
            "is not a known page or API path template",
        ),
        (
            error.is_none_or(|value| names::ERROR_CODES.contains(&value.code.as_str())),
            "error.code",
            "is not an accepted error code",
        ),
        (
            error.is_none_or(|value| names::ERROR_TYPES.contains(&value.kind.as_str())),
            "error.type",
            "is not an accepted error type",
        ),
    ];
    match rules.into_iter().find(|(accepted, ..)| !accepted) {
        Some((_, field, rule)) => Err((field, rule)),
        None => Ok(()),
    }
}
