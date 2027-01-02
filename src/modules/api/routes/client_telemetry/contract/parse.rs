use serde_path_to_error::Segment;

use super::TelemetryBatch;
use crate::modules::api::service::{ApiError, Refusal};

/// Every field name of the schema. A path never shows another key, as that key is input.
#[rustfmt::skip]
const FIELDS: [&str; 22] = [
    "spans", "traceId", "spanId", "parentSpanId", "name", "startTimeUnixMs", "durationMs",
    "attributes", "error", "http.request.method", "http.response.status_code", "http.route",
    "runId", "threadId", "previousThreadId", "duration_ms", "message_count", "expected_count",
    "previous_count", "content_count", "code", "type",
];

/// Parses a body. The parser message can quote the input, so only its kind is passed on.
pub(super) fn parse(body: &[u8]) -> Result<TelemetryBatch, ApiError> {
    let mut json = serde_json::Deserializer::from_slice(body);
    let batch = serde_path_to_error::deserialize(&mut json).map_err(|error| {
        let field = field(error.path());
        refused(field, error.inner())
    })?;
    json.end()
        .map_err(|error| refused("body".to_string(), &error))?;
    Ok(batch)
}

/// The path of the refused value, cut at the first key that is not in the schema.
fn field(path: &serde_path_to_error::Path) -> String {
    let mut out = String::new();
    for segment in path {
        match segment {
            Segment::Seq { index } => {
                out.push('[');
                out.push_str(&index.to_string());
                out.push(']');
            }
            Segment::Map { key } if FIELDS.contains(&key.as_str()) => {
                if !out.is_empty() {
                    out.push('.');
                }
                out.push_str(key);
            }
            _ => break,
        }
    }
    if out.is_empty() {
        out.push_str("body");
    }
    out
}

/// The error for one parse failure.
fn refused(field: String, error: &serde_json::Error) -> ApiError {
    let message = error.to_string();
    let rule = if !error.is_data() {
        format!(
            "is not valid JSON at line {} column {}",
            error.line(),
            error.column()
        )
    } else if message.starts_with("unknown field") {
        "has a field that is not in the schema".to_string()
    } else if let Some(name) = missing_field(&message) {
        format!("lacks the required field {name}")
    } else if message.starts_with("duplicate field") {
        "has a field twice".to_string()
    } else {
        "has a value of the wrong type or format".to_string()
    };
    ApiError::InvalidTelemetry(Refusal { field, rule })
}

/// The schema name in a "missing field" message.
fn missing_field(message: &str) -> Option<&str> {
    let name = message.strip_prefix("missing field `")?.split('`').next()?;
    FIELDS.contains(&name).then_some(name)
}
