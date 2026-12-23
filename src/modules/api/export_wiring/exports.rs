/// Re-exports evidence-facing API contracts.
#[path = "../exports/evidence.rs"]
mod api_exports_evidence;
/// Re-exports Flow and versioning API contracts.
#[path = "../exports/flows.rs"]
mod api_exports_flows;
/// Re-exports foundational API contracts.
#[path = "../exports/foundation.rs"]
mod api_exports_foundation;
/// Re-exports MCP API contracts.
#[path = "../exports/mcp.rs"]
mod api_exports_mcp;
/// Re-exports Report and Run API contracts.
#[path = "../exports/reports_and_runs.rs"]
mod api_exports_reports_and_runs;
/// Re-exports System, settings, and persistence API contracts.
#[path = "../exports/systems_and_storage.rs"]
mod api_exports_systems_and_storage;
/// Re-exports `RunSuite` and Workspace API contracts.
#[path = "../exports/run_suites_and_workspaces.rs"]
mod api_exports_run_suites_and_workspaces;

pub(crate) use api_exports_evidence::*;
pub(crate) use api_exports_flows::*;
pub(crate) use api_exports_foundation::*;
pub(crate) use api_exports_mcp::*;
pub(crate) use api_exports_reports_and_runs::*;
pub(crate) use api_exports_systems_and_storage::*;
pub(crate) use api_exports_run_suites_and_workspaces::*;
pub use routes_service::Settings;
pub use routes_state::AppState;

#[cfg(test)]
#[path = "test_support.rs"]
mod test_support_exports;
#[cfg(test)]
pub(crate) use test_support_exports::*;
