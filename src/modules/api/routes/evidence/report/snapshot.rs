use super::Value;

/// Extracts persisted artifacts from the current or final manager snapshot.
pub(crate) fn extract_artifacts(
    current: Option<&Value>,
    last_result: Option<&Value>,
) -> Vec<Value> {
    current
        .and_then(|value| value.get("artifacts"))
        .or_else(|| last_result.and_then(|value| value.get("container")?.get("artifacts")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}
