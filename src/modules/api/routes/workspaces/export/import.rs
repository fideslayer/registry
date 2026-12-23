use semver::Version;
use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use super::{WorkspaceExportEnvironment, WorkspaceExportSystem};

/// Typed request body accepted by the Registry-owned workspace import endpoint.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImport {
    /// Semantic Version 2.0.0 of the workspace-transfer document.
    #[schema(value_type = String, format = "semver")]
    pub(crate) version: Version,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<WorkspaceExportSystem>,
    /// Shared Environments by key, stored under the importing Workspace. Omitted when none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) shared_environments: BTreeMap<String, WorkspaceExportEnvironment>,
}

/// Server-owned resources created or reused by a workspace import.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportResult {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<crate::modules::api::service::systems_route::System>,
    /// Non-blocking Flow notices from the same measurement as the plan; empty when none.
    pub(crate) warnings: Vec<super::super::import_plan::WorkspaceImportPlanWarning>,
}

#[cfg(test)]
mod tests {
    use semver::Version;

    use super::WorkspaceImport;

    #[test]
    fn deserializes_a_semantic_version_with_the_semver_crate() {
        let document =
            serde_json::from_str::<WorkspaceImport>(r#"{"version":"2.0.0","systems":[]}"#)
                .expect("valid Semantic Version document");

        assert_eq!(document.version, Version::new(2, 0, 0));
    }

    #[test]
    fn rejects_a_non_semantic_version_during_deserialization() {
        assert!(
            serde_json::from_str::<WorkspaceImport>(r#"{"version":"2","systems":[]}"#).is_err()
        );
    }
}
