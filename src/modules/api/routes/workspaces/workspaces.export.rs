#[path = "workspaces.export.contracts.rs"]
/// Provides Workspace transfer document contracts.
mod contracts;
#[path = "workspaces.export.handler.rs"]
/// Provides the Workspace export route handler.
mod handler;
#[path = "workspaces.export.import.rs"]
/// Provides Workspace import result contracts.
mod import;
#[path = "workspaces.export.projection.rs"]
/// Provides Workspace export projection behavior.
mod projection;

pub(crate) use contracts::{
    WorkspaceExport, WorkspaceExportEnvironment, WorkspaceExportFlow, WorkspaceExportSystem,
    WORKSPACE_TRANSFER_VERSION,
};
pub(crate) use handler::{__path_export_workspace, export_workspace};
pub(crate) use import::{WorkspaceImport, WorkspaceImportResult};
