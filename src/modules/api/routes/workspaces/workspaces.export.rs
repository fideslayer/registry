#[path = "export/contracts.rs"]
/// Provides Workspace transfer document contracts.
mod contracts;
#[path = "export/handler.rs"]
/// Provides the Workspace export route handler.
mod handler;
#[path = "export/import.rs"]
/// Provides Workspace import result contracts.
mod import;
#[path = "export/stale_approval_default.rs"]
/// Provides the default stale PR approval choice of a transferred System.
mod stale_approval_default;
#[path = "export/projection.rs"]
/// Provides Workspace export projection behavior.
mod projection;

#[cfg(test)]
#[path = "export/tests/projection_tests.rs"]
mod projection_tests;

#[cfg(test)]
#[path = "export/tests/ordering_tests.rs"]
mod ordering_tests;

#[cfg(test)]
#[path = "export/tests/stale_approval_tests.rs"]
mod stale_approval_tests;

#[cfg(test)]
#[path = "export/tests/property_tests.rs"]
mod property_tests;

pub(crate) use contracts::{
    WorkspaceExport, WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem,
    WORKSPACE_TRANSFER_VERSION,
};
pub(crate) use handler::{__path_export_workspace, export_workspace};
pub(crate) use import::{WorkspaceImport, WorkspaceImportResult};
pub(crate) use stale_approval_default::dismisses_by_default;

/// Exposes the production export projection to the import module's roundtrip tests.
#[cfg(test)]
pub(in crate::modules::api::service::workspaces_route) use projection::export_systems;
