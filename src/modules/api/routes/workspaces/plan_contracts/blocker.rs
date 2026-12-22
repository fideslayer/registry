use serde::{Deserialize, Serialize};

/// A Registry-owned reason an import plan cannot be approved.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanBlocker {
    /// Holds the `code` value.
    pub(in super::super) code: String,
    /// Holds the `message` value.
    pub(in super::super) message: String,
    /// Holds the `resource_type` value.
    pub(in super::super) resource_type: String,
    /// Holds the `resource_key` value.
    pub(in super::super) resource_key: String,
}
