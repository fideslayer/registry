use super::RunSuite;
use crate::modules::api::service::{Flow, Run};

/// Response body returned after starting a Run Suite.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub(crate) struct StartRunSuiteResponse {
    /// Parent Run Suite record.
    pub(crate) run_suite: RunSuite,
    /// Flow Run records created by this start request.
    pub(crate) runs: Vec<Run>,
    /// Flow definitions selected for this Run Suite.
    pub(crate) flows: Vec<Flow>,
}
