use serde::{Deserialize, Serialize};

use super::action::WorkspaceImportPlanAction;

/// Planned action for one imported System.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSystem {
    /// Holds the `name` value.
    pub(in super::super) name: String,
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
    /// Holds the `instructions` value.
    pub(in super::super) instructions: String,
    /// Holds the `action` value.
    pub(in super::super) action: WorkspaceImportPlanAction,
}
