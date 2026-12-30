use super::{load_runs, merge_from_manager, save_run, ApiError, AppState, Arc, RunStatus, Value};

/// Refreshes the active run from the manager status endpoint.
pub(crate) async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = state.with_db(|db| {
        Ok(load_runs(db)?.into_iter().find(|item| {
            matches!(
                item.run.status,
                RunStatus::Running | RunStatus::Initializing
            )
        }))
    })?;
    let Some(mut stored) = running else {
        return Ok(());
    };

    let response = state
        .client
        .get(format!("{}/status", state.settings.manager_base_url))
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(());
    }
    let status: Value = response.json().await?;
    let before = stored.run.status;
    merge_from_manager(&mut stored, &status);

    state.with_db(|db| save_run(db, &stored))?;
    // The list routes call this often, so only a new status updates the check.
    if stored.run.status != before {
        crate::modules::api::service::github_app_checks::publish_pr_check(state, &stored.run.id);
    }
    Ok(())
}
