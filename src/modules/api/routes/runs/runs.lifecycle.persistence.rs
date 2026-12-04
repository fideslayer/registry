use super::{save_run, ApiError, AppState, StoredRun};

/// Persists a lifecycle mutation to its stored Run record.
pub(super) fn save_stored_run(state: &AppState, stored: &StoredRun) -> Result<(), ApiError> {
    state.with_db(|db| save_run(db, stored))
}
