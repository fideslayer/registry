use serde::{Deserialize, Deserializer};

#[cfg(test)]
#[path = "update.request_tests.rs"]
mod tests;

fn deserialize_optional_non_empty_string<'de, D>(
    deserializer: D,
    field: &str,
) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)
        .map(|value| value.map(|value| value.trim().to_string()))
        .and_then(|value| {
            value.map_or(Ok(None), |value| {
                (!value.is_empty())
                    .then_some(value)
                    .ok_or_else(|| serde::de::Error::custom(format!("{field} must not be blank")))
                    .map(Some)
            })
        })
}

fn deserialize_optional_non_empty_name<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_optional_non_empty_string(deserializer, "name")
}

fn deserialize_optional_non_empty_skill<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_optional_non_empty_string(deserializer, "skill")
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Partial update request for one persisted Flow.
pub(crate) struct UpdateFlowRequest {
    /// Optional replacement human-readable Flow name.
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_name")]
    #[schema(min_length = 1)]
    pub(crate) name: Option<String>,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `skill` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. The reference is a Flow-composition token, not a
    /// URL. Do not add target URLs, hostnames, ports, deployment names, credentials, or execution
    /// location. The selected Registry-owned Environment supplies target-specific access
    /// instructions when a Run is created.
    #[serde(default, deserialize_with = "deserialize_optional_non_empty_skill")]
    #[schema(min_length = 1)]
    pub(crate) skill: Option<String>,
}
