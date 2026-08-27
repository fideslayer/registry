use serde::Deserialize;

use crate::modules::api::service::EnvironmentRef;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request to create a Run for a persisted Flow.
pub struct CreateRunRequest {
    /// Flow identifier that owns the new Run.
    pub(crate) flow_id: String,
    /// Optional deployment Environment identity for the application under test.
    /// It is distinct from the agent execution layer selected when this Ready Run
    /// is executed.
    pub(crate) environment: Option<EnvironmentRef>,
}
