use std::collections::BTreeMap;

use crate::modules::api::tags::Tags;
use semver::Version;
use serde::{Deserialize, Serialize};

/// Semantic Version 2.0.0 currently supported by workspace transfers.
pub(crate) const WORKSPACE_TRANSFER_VERSION: Version = Version::new(2, 0, 0);

/// Portable Registry-owned data exported from a Workspace.
///
/// Declaration order defines JSON property order. The root is the explicit
/// exception: `version`, then `systems`. Nested transfer structs use `name`,
/// then `environments` when present, then remaining properties lexically.
/// Environment map entries are domain keys, not schema properties.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExport {
    /// Semantic Version 2.0.0 of the workspace-transfer document.
    #[schema(value_type = String, format = "semver")]
    pub(crate) version: Version,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<WorkspaceExportSystem>,
}

/// One System and its portable children in a workspace transfer document.
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, utoipa::ToSchema,
)]
pub(crate) struct WorkspaceExportSystem {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// PR gate rule of the System. Written only when it is not the default; absent means the default.
    #[serde(default, skip_serializing_if = "is_default_gate_rule")]
    pub(crate) pr_gate_approval: crate::modules::api::service::systems_route::PrGateApproval,
    /// Holds the `environments` value.
    pub(crate) environments: BTreeMap<String, WorkspaceExportEnvironment>,
    /// Whether a new commit dismisses the PR approval, like GitHub's "Dismiss stale pull
    /// request approvals when new commits are pushed". Omitted means `true`.
    #[serde(
        default = "dismisses_by_default",
        skip_serializing_if = "is_dismissing"
    )]
    #[schema(default = true)]
    pub(crate) dismiss_stale_approvals: bool,
    /// Holds the `flows` value.
    pub(crate) flows: Vec<WorkspaceExportFlow>,
}

/// Default for a System document that omits the stale approval choice.
const fn dismisses_by_default() -> bool {
    true
}

/// Omits the default stale approval choice from the transfer document.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde skip_serializing_if passes &bool")]
const fn is_dismissing(value: &bool) -> bool {
    *value
}

/// Portable Flow data which excludes server-owned identifiers and timestamps.
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, utoipa::ToSchema,
)]
pub(crate) struct WorkspaceExportFlow {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `instructions` value.
    pub(crate) instructions: String,
    /// Optional validated Mermaid source for rendering the Flow's composition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mermaid_flowchart: Option<String>,
    /// User-assigned labels for finding and grouping reusable Flows.
    #[serde(default, skip_serializing_if = "Tags::is_empty")]
    pub(crate) tags: Tags,
}

/// Portable Environment data which is scoped by its containing System.
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, utoipa::ToSchema,
)]
pub(crate) struct WorkspaceExportEnvironment {
    /// Holds the `prompt` value.
    pub(crate) prompt: String,
}

/// Keeps the default rule out of the export, so older systems export byte-identically.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde skip_serializing_if passes the field by reference"
)]
const fn is_default_gate_rule(
    approval: &crate::modules::api::service::systems_route::PrGateApproval,
) -> bool {
    matches!(
        approval,
        crate::modules::api::service::systems_route::PrGateApproval::AgentResult
    )
}
