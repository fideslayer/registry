use std::collections::BTreeMap;

use super::super::super::export::WorkspaceExportEnvironment;
use crate::modules::api::service::{ApiError, AppState};

/// Upserts the imported shared Environments under the importing Workspace.
///
/// Keys are unique per Workspace, so an existing key takes the imported prompt and keeps
/// its original creation time. Entries missing from the document are left in place.
pub(super) fn persist_imported_shared_environments(
    state: &AppState,
    workspace_id: &str,
    shared_environments: &BTreeMap<String, WorkspaceExportEnvironment>,
) -> Result<(), ApiError> {
    if shared_environments.is_empty() {
        return Ok(());
    }
    if shared_environments
        .iter()
        .any(|(key, environment)| key.trim().is_empty() || environment.prompt.trim().is_empty())
    {
        return Err(ApiError::BadRequest(
            "environment key and prompt are required".to_string(),
        ));
    }
    let created_at = crate::modules::api::clock::now_rfc3339();
    state.with_db(|db| {
        for (key, environment) in shared_environments {
            db.execute(
                "INSERT INTO shared_environments (workspace_id, environment_key, initial_prompt, created_at) \
                 VALUES ($1, $2, $3, $4) \
                 ON CONFLICT (workspace_id, environment_key) \
                 DO UPDATE SET initial_prompt = EXCLUDED.initial_prompt",
                &[
                    &workspace_id,
                    &key.as_str(),
                    &environment.prompt.trim(),
                    &created_at.as_str(),
                ],
            )?;
        }
        Ok(())
    })
}
