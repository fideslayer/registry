use serde::{Deserialize, Deserializer, Serialize};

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

#[cfg(test)]
#[path = "flows.shared_tests.rs"]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    pub(crate) id: String,
    /// Owning System id. Product authorization is scoped to this shared System resource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: String,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `skill` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. The reference is a Flow-composition token, not a
    /// URL. Do not include target URLs, hostnames, ports, deployment names, credentials, or
    /// execution location. The selected Registry-owned Environment supplies target-specific access
    /// instructions when a Run is created.
    #[serde(default, alias = "goal")]
    pub(crate) skill: String,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[path = "flows.access.rs"]
pub(crate) mod access_policy;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Update flow request data used by the product API server.
pub struct UpdateFlowRequest {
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

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Owning System id for this Flow.
    pub(crate) system_id: Option<String>,
    /// Name value for this API data type.
    pub(crate) name: Option<String>,
    /// Reusable, environment-agnostic instruction that defines a standalone Flow or composes named Flows.
    ///
    /// A `/flow-name` string in `skill` calls the Flow named `flow-name`; referenced Flows run in
    /// textual order before the next instruction. The reference is a Flow-composition token, not a
    /// URL. Do not include target URLs, hostnames, ports, deployment names, credentials, or
    /// execution location. The selected Registry-owned Environment supplies target-specific access
    /// instructions when a Run is created.
    pub(crate) skill: String,
}
