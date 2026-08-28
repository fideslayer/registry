use serde::{Deserialize, Serialize};

/// Action Registry would take for one imported resource.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspaceImportPlanAction {
    /// Represents the `Create` case.
    Create,
    /// Represents the `Reuse` case.
    Reuse,
    /// Represents the `Update` case.
    Update,
    /// Represents the `Unchanged` case.
    Unchanged,
    /// Represents the `Conflict` case.
    Conflict,
}

/// Counts of actions in a workspace import plan.
#[derive(Clone, Debug, Default, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSummary {
    /// Holds the `systems_create` value.
    pub(super) systems_create: usize,
    /// Holds the `systems_reuse` value.
    pub(super) systems_reuse: usize,
    /// Holds the `flows_create` value.
    pub(super) flows_create: usize,
    /// Holds the `environments_create` value.
    pub(super) environments_create: usize,
    /// Holds the `environments_update` value.
    pub(super) environments_update: usize,
    /// Holds the `environments_unchanged` value.
    pub(super) environments_unchanged: usize,
    /// Holds the `conflicts` value.
    pub(super) conflicts: usize,
}

/// Planned action for one imported System.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSystem {
    /// Holds the `name` value.
    pub(super) name: String,
    /// Holds the `action` value.
    pub(super) action: WorkspaceImportPlanAction,
}

/// Planned action and proposed content for one imported Flow.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanFlow {
    /// Holds the `system` value.
    pub(super) system: String,
    /// Holds the `name` value.
    pub(super) name: String,
    /// Holds the `skill` value.
    pub(super) skill: String,
    /// Holds the `action` value.
    pub(super) action: WorkspaceImportPlanAction,
}

/// Planned before/after values for one imported Environment.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanEnvironment {
    /// Holds the `system` value.
    pub(super) system: String,
    /// Holds the `key` value.
    pub(super) key: String,
    /// Holds the `current_system` value.
    pub(super) current_system: Option<String>,
    /// Holds the `current_prompt` value.
    pub(super) current_prompt: Option<String>,
    /// Holds the `proposed_prompt` value.
    pub(super) proposed_prompt: String,
    /// Holds the `action` value.
    pub(super) action: WorkspaceImportPlanAction,
}

/// A Registry-owned reason an import plan cannot be approved.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanBlocker {
    /// Holds the `code` value.
    pub(super) code: String,
    /// Holds the `message` value.
    pub(super) message: String,
    /// Holds the `resource_type` value.
    pub(super) resource_type: String,
    /// Holds the `resource_key` value.
    pub(super) resource_key: String,
}

/// Registry-owned preview awaiting an explicit decision.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlan {
    /// Holds the `plan_id` value.
    pub(super) plan_id: String,
    /// Holds the `workspace_id` value.
    pub(super) workspace_id: String,
    /// Holds the `status` value.
    pub(super) status: String,
    /// Holds the `valid` value.
    pub(crate) valid: bool,
    /// Holds the `summary` value.
    pub(super) summary: WorkspaceImportPlanSummary,
    /// Holds the `systems` value.
    pub(super) systems: Vec<WorkspaceImportPlanSystem>,
    /// Holds the `flows` value.
    pub(super) flows: Vec<WorkspaceImportPlanFlow>,
    /// Holds the `environments` value.
    pub(super) environments: Vec<WorkspaceImportPlanEnvironment>,
    /// Holds the `blockers` value.
    pub(super) blockers: Vec<WorkspaceImportPlanBlocker>,
}

/// Persisted import document and state fingerprint for a pending plan.
pub(crate) struct StoredWorkspaceImportPlan {
    /// Holds the `document` value.
    pub(crate) document: super::super::export::WorkspaceImport,
    /// Holds the `fingerprint` value.
    pub(crate) fingerprint: String,
    /// Holds the `status` value.
    pub(crate) status: String,
}
