use serde::{Deserialize, Serialize};

use crate::modules::api::service::{ApiError, Report};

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
    /// Optional safe Mermaid flowchart source that documents this Flow.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schema(min_length = 1, max_length = 20480)]
    pub(crate) mermaid_flowchart: String,
    /// Stable identifiers for active System-owned Reports evaluated during each Run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) report_ids: Vec<String>,
    /// Created at value for this API data type.
    pub(crate) created_at: String,
}

#[path = "flows.access.rs"]
/// Provides internal `access_policy` behavior.
pub(crate) mod access_policy;

#[path = "flowchart.rs"]
pub(crate) mod flowchart;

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
    /// Optional safe Mermaid flowchart source that documents this Flow.
    #[schema(min_length = 1, max_length = 20480)]
    pub(crate) mermaid_flowchart: Option<String>,
    /// Active Report identifiers owned by the same System as this Flow.
    #[serde(default)]
    pub(crate) report_ids: Vec<String>,
}

/// Rejects report links that are unavailable or owned by a different System.
pub(crate) fn validate_report_ids(
    report_ids: &[String],
    system_id: &str,
    reports: &[Report],
) -> Result<(), ApiError> {
    if report_ids.iter().all(|report_id| {
        reports
            .iter()
            .any(|report| report.id == *report_id && report.system_id == system_id)
    }) {
        Ok(())
    } else {
        Err(ApiError::BadRequest(
            "report_ids must reference active Reports owned by the Flow System".to_string(),
        ))
    }
}
