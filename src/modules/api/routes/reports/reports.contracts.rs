use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
/// Reusable agent-validation template owned by one System.
pub(crate) struct Report {
    /// Stable report identifier.
    pub(crate) id: String,
    /// System that owns this standalone report template.
    pub(crate) system_id: String,
    /// Human-readable report name.
    pub(crate) name: String,
    /// Optional explanation of the validation focus.
    pub(crate) description: Option<String>,
    /// Structured agent-validation questions and evidence requirements.
    pub(crate) template: Value,
    /// Creation timestamp.
    pub(crate) created_at: String,
    /// Last update timestamp.
    pub(crate) updated_at: String,
    /// Soft-deletion timestamp, retained for auditability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) deleted_at: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request for creating a System-owned report template.
pub(crate) struct CreateReportRequest {
    /// Owning System identifier.
    pub(crate) system_id: String,
    /// Report name.
    pub(crate) name: String,
    /// Optional description of the validation objective.
    pub(crate) description: Option<String>,
    /// Structured template used by agents during validation.
    pub(crate) template: Value,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request for replacing the editable contents of a report template.
pub(crate) struct UpdateReportRequest {
    /// Report name.
    pub(crate) name: String,
    /// Optional description of the validation objective.
    pub(crate) description: Option<String>,
    /// Structured template used by agents during validation.
    pub(crate) template: Value,
}
