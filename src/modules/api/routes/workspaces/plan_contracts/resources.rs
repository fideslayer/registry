use serde::{Deserialize, Serialize};

use super::action::WorkspaceImportPlanAction;

/// Planned action for one imported System.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSystem {
    /// Existing destination identity for stale-plan detection.
    #[serde(default)]
    pub(in super::super) id: Option<String>,
    /// Holds the `name` value.
    pub(in super::super) name: String,
    /// Proposed stale PR approval choice; included in approval identity.
    #[serde(default = "super::super::super::export::dismisses_by_default")]
    pub(in super::super) dismiss_stale_approvals: bool,
    /// Holds the `action` value.
    pub(in super::super) action: WorkspaceImportPlanAction,
}

/// Planned action and proposed content for one imported Flow.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanFlow {
    /// Holds the `system` value.
    pub(in super::super) system: String,
    /// Holds the `name` value.
    pub(in super::super) name: String,
    /// Existing destination identifier, absent for new resources.
    #[serde(default)]
    pub(in super::super) id: Option<String>,
    /// Digest of the current destination, used to detect stale approvals.
    #[serde(default)]
    pub(in super::super) current_revision: Option<String>,
    /// Proposed diagram, included in approval identity.
    #[serde(default)]
    pub(in super::super) mermaid_flowchart: String,
    /// Holds the `instructions` value.
    pub(in super::super) instructions: String,
    /// Holds the `action` value.
    pub(in super::super) action: WorkspaceImportPlanAction,
}
