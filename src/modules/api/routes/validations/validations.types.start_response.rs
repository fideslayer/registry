use super::Validation;
use crate::modules::api::service::{Flow, Run};

/// Response body returned after triggering a grouped manual run.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub(crate) struct StartValidationRunsResponse {
    /// Canonical parent Validation record.
    pub(crate) validation: Validation,
    /// Transitional compatibility alias for older Release Check clients.
    pub(crate) release_check: Validation,
    /// Flow Run records created by this trigger.
    pub(crate) runs: Vec<Run>,
    /// Flow definitions selected for this grouped run.
    pub(crate) flows: Vec<Flow>,
}
