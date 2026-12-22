use serde::{Deserialize, Serialize};

/// Counts of actions in a workspace import plan.
#[derive(Clone, Debug, Default, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSummary {
    /// Holds the `systems_create` value.
    pub(in super::super) systems_create: usize,
    /// Holds the `systems_reuse` value.
    pub(in super::super) systems_reuse: usize,
    /// Holds the `flows_create` value.
    pub(in super::super) flows_create: usize,
    /// Existing Flows whose portable content changes.
    #[serde(default)]
    pub(in super::super) flows_update: usize,
    /// Existing Flows with identical portable content.
    #[serde(default)]
    pub(in super::super) flows_unchanged: usize,
    /// Holds the `environments_create` value.
    pub(in super::super) environments_create: usize,
    /// Holds the `environments_update` value.
    pub(in super::super) environments_update: usize,
    /// Holds the `environments_unchanged` value.
    pub(in super::super) environments_unchanged: usize,
    /// Holds the `conflicts` value.
    pub(in super::super) conflicts: usize,
}
