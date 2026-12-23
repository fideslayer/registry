use serde_json::Value;

/// Extracts evidence references that support a single requirement.
pub(super) fn evidence_refs_for_requirement(value: &Value, requirement: &str) -> Vec<String> {
    let token = requirement
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if token.is_empty() || !value.to_string().to_lowercase().contains(&token) {
        return Vec::new();
    }
    evidence_refs(value)
}

/// Traverses answer values for evidence reference arrays.
fn evidence_refs(value: &Value) -> Vec<String> {
    match value {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, val)| {
                if key == "evidence_refs" || key == "evidence" {
                    string_array(val)
                } else {
                    evidence_refs(val)
                }
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(evidence_refs).collect(),
        _ => Vec::new(),
    }
}

/// Converts a JSON string array into owned evidence references.
fn string_array(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ToString::to_string)
        .collect()
}
