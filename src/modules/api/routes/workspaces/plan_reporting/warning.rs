use serde::{Deserialize, Serialize};

/// A non-blocking import-plan notice for one proposed Flow.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanWarning {
    /// Stable warning identifier, such as `flow_instructions_budget`.
    pub(in super::super) code: String,
    /// Name of the System that owns the Flow.
    pub(in super::super) system: String,
    /// Name of the Flow the warning describes.
    pub(in super::super) flow: String,
    /// Measured visible lines for the Flow instructions.
    pub(in super::super) rows: usize,
    /// Visible-line limit the Flow exceeds.
    pub(in super::super) limit: usize,
    /// Author-facing explanation of the warning.
    pub(in super::super) message: String,
}
