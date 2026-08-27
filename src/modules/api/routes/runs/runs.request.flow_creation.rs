use serde::Deserialize;

use crate::modules::api::service::EnvironmentRef;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Create-run-for-flow request data used by the product API server.
pub struct CreateRunForFlowRequest {
    /// Optional deployment Environment selected for this run. This chooses the
    /// application target under test; it does not select the agent execution layer.
    pub(crate) environment: Option<EnvironmentRef>,
}
