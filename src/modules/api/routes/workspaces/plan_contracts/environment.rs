use serde::{Deserialize, Serialize};

use super::action::WorkspaceImportPlanAction;

/// Planned before/after values for one imported Environment.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanEnvironment {
    /// Holds the `system` value.
    pub(in super::super) system: String,
    /// Holds the `key` value.
    pub(in super::super) key: String,
    /// Holds the `current_system` value.
    pub(in super::super) current_system: Option<String>,
    /// Holds the `current_prompt` value.
    pub(in super::super) current_prompt: Option<String>,
    /// Holds the `proposed_prompt` value.
    pub(in super::super) proposed_prompt: String,
    /// Holds the `action` value.
    pub(in super::super) action: WorkspaceImportPlanAction,
}
