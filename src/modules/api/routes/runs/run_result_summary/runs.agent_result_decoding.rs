use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Decodes legacy and numeric agent-result values into bounded scores.
pub(super) fn deserialize_agent_result<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| match value {
        Value::Number(number) => number
            .as_f64()
            .filter(|score| (0.0..=1.0).contains(score) && score.is_finite()),
        Value::String(status) if status == "pass" => Some(1.0),
        Value::String(status) if status == "failed" => Some(0.0),
        _ => None,
    }))
}
