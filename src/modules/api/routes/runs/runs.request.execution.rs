use serde::Deserialize;

use crate::modules::api::service::RunExecutionTarget;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Explicit request to execute a previously created Run.
pub struct ExecuteRunRequest {
    /// Handling selected after the deployment environment and Run have already
    /// been chosen. `local_agent` hands the Run to the user's own agent without
    /// launching a `FidesLayer` runtime. `remote` is reserved for `FidesLayer`'s
    /// managed runtime and is currently unavailable.
    pub(crate) execution_target: RunExecutionTarget,
}
