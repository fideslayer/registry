use serde::{Deserialize, Deserializer};

#[cfg(test)]
#[path = "update.request_tests.rs"]
mod tests;

fn deserialize_non_empty_string<'de, D>(deserializer: D, field: &str) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    let value = value.trim();
    if value.is_empty() {
        return Err(serde::de::Error::custom(format!(
            "{field} must not be blank"
        )));
    }
    Ok(value.to_string())
}

fn deserialize_non_empty_name<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_non_empty_string(deserializer, "name")
}

fn deserialize_non_empty_skill<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_non_empty_string(deserializer, "skill")
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Full replacement request for one persisted Flow.
pub(crate) struct UpdateFlowRequest {
    /// Human-readable Flow name.
    #[serde(deserialize_with = "deserialize_non_empty_name")]
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `skill` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. The reference is a Flow-composition token, not a
    /// URL. Do not add target URLs, hostnames, ports, deployment names, credentials, or execution
    /// location. The selected Registry-owned Environment supplies target-specific access
    /// instructions when a Run is created.
    #[serde(deserialize_with = "deserialize_non_empty_skill")]
    #[schema(min_length = 1)]
    pub(crate) skill: String,
}
