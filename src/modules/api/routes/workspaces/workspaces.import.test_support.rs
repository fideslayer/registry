use super::{export::WorkspaceImport, import_plan::build_workspace_import_plan};
use crate::modules::api::service::{ApiError, AppState};

/// Returns the authoritative plan projection for database regression tests.
pub(crate) fn import_plan_for_test(state: &AppState, request: &WorkspaceImport) -> Result<serde_json::Value, ApiError> {
    let (plan, _) = build_workspace_import_plan(state, "workspace-main", request)?;
    Ok(serde_json::to_value(plan)?)
}
