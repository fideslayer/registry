use serde::{Deserialize, Serialize};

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
    /// Reusable instruction that defines the user journey to validate.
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
    #[schema(min_length = 1)]
    pub(crate) name: String,
    /// Reusable instruction the Flow validates.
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
    /// Reusable instruction that defines the user journey to validate.
    pub(crate) skill: String,
}
