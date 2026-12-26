use super::{ClientSpan, TelemetryBatch};
use crate::modules::api::service::{ApiError, Refusal};

#[path = "rules.rs"]
/// Checks each value of one span against its fixed list or bound.
mod rules;
#[path = "parse.rs"]
/// Parses the body and names the field a parse error is about.
mod parse;

/// Maximum spans in one batch.
const MAX_SPANS: usize = 32;

/// Decodes a hex id of exactly `N` bytes that is not zero.
pub(crate) fn hex_id<const N: usize>(value: &str) -> Option<[u8; N]> {
    let mut id = [0; N];
    hex::decode_to_slice(value, &mut id).ok()?;
    (id != [0; N]).then_some(id)
}

impl TelemetryBatch {
    /// Parses and checks one body; the whole batch is refused for one bad value.
    pub(crate) fn read(body: &[u8]) -> Result<Self, ApiError> {
        let batch: Self = parse::parse(body)?;
        if !(1..=MAX_SPANS).contains(&batch.spans.len()) {
            return Err(refused("spans".to_string(), "must hold 1 to 32 spans"));
        }
        for (index, span) in batch.spans.iter().enumerate() {
            rules::check(span).map_err(|(field, rule)| refused(format!("spans[{index}].{field}"), rule))?;
        }
        Ok(batch)
    }
}

/// The error for one refused field.
fn refused(field: String, rule: &str) -> ApiError {
    ApiError::InvalidTelemetry(Refusal {
        field,
        rule: rule.to_string(),
    })
}
