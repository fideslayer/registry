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
