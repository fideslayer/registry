use super::{export::WorkspaceImport, import_plan::build_workspace_import_plan};
use crate::modules::api::service::{ApiError, AppState};

/// Returns the authoritative plan projection for database regression tests.
pub(crate) fn import_plan_for_test(state: &AppState, request: &WorkspaceImport) -> Result<serde_json::Value, ApiError> {
    let (plan, _) = build_workspace_import_plan(state, "workspace-main", request)?;
    Ok(serde_json::to_value(plan)?)
}

/// Seeds a pre-policy pending plan and returns its identity and server fingerprint.
pub(crate) fn legacy_import_plan_for_test(state: &AppState, request: &WorkspaceImport) -> Result<(String, String), ApiError> {
    let (_, fingerprint) = build_workspace_import_plan(state, "workspace-main", request)?;
    let id = uuid::Uuid::new_v4();
    let document = serde_json::to_string(request)?;
    state.with_db(|db| {
        db.execute("INSERT INTO workspace_import_plans (id, workspace_id, document, fingerprint, status) VALUES ($1, 'workspace-main', $2::text::jsonb, $3, 'pending')", &[&id, &document, &fingerprint])?;
        Ok(())
    })?;
    Ok((id.to_string(), fingerprint))
}

/// Exercises the same serializable validation guard used by direct import and preview.
pub(crate) fn import_fingerprint_for_test(state: &AppState, request: &WorkspaceImport, fingerprint: &str) -> Result<(), ApiError> {
    super::import::import_transaction(state, |transaction| {
        super::import_plan::require_fingerprint(transaction, "workspace-main", request, fingerprint)
    })
}
