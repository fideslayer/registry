use super::{ApiError, AppState, Arc};
use crate::modules::api::action_origin_actor_read::load_run_actors;
use crate::modules::api::run_response::RunActorFields;

/// Reads who started and who reviewed a Run, for its evidence bundle.
pub(crate) fn run_actor_fields(
    state: &Arc<AppState>,
    run_id: &str,
) -> Result<RunActorFields, ApiError> {
    Ok(RunActorFields::new(
        state.with_db(|db| load_run_actors(db, run_id))?,
    ))
}
