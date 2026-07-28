use super::{load_runs, ApiError, AppState, Arc, Json, Run, State};

use crate::modules::api::service::runs_status::refresh_running_run;
use crate::modules::api::service::process_due_schedules;

/// List runs operation for the product API server.
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Run>>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    if let Err(err) = process_due_schedules(&state).await {
        eprintln!("failed to process schedules: {err}");
    }
    let db = state.lock_db()?;
    Ok(Json(
        load_runs(&db)?.into_iter().map(|item| item.run).collect(),
    ))
}
