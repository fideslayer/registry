use super::{load_runs, merge_from_manager, save_run, ApiError, AppState, Arc, RunStatus};
use crate::modules::api::service::run_create_service::manager_json;

/// Refreshes the active run from the manager status endpoint. A failed manager call leaves the run as it is.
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

    // manager_json logs the failure, so a failed status call only skips this refresh.
    let Ok(status) = manager_json(
        state
            .client
            .get(format!("{}/status", state.settings.manager_base_url)),
        "status",
    )
    .await
    else {
        return Ok(());
    };
    merge_from_manager(&mut stored, &status);

    state.with_db(|db| save_run(db, &stored))?;
    Ok(())
}
