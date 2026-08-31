use serde::Deserialize;
use serde_json::Value;

use crate::modules::api::service::EnvironmentRef;

/// Request body for creating a validation/run set.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct CreateValidationRequest {
    /// Product change context under review.
    #[schema(value_type = Object)]
    pub(crate) change_context: Value,
    /// Selected system-scoped Environment identity.
    pub(crate) environment: EnvironmentRef,
    /// Flow ids to run/review as one validation.
    pub(crate) flow_ids: Vec<String>,
    /// Optional run ids already started for this validation.
    #[serde(default)]
    pub(crate) run_ids: Vec<String>,
}

/// Request body for the unified manual run trigger endpoint.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub(crate) struct StartValidationRunsRequest {
    /// Product change context under review.
    #[serde(default)]
    #[schema(value_type = Object)]
    pub(crate) change_context: Value,
    /// Selected system-scoped Environment identity shared by every Flow Run.
    pub(crate) environment: EnvironmentRef,
    /// Flow ids to trigger as one validation/run set.
    pub(crate) flow_ids: Vec<String>,
}
