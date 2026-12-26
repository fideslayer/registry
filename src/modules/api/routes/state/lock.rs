use std::sync::MutexGuard;

use super::AppState;
use crate::modules::api::service::{routes_state_database::DatabaseConnection, ApiError};

impl AppState {
    /// Locks the database connection for synchronous setup and test code.
    ///
    /// Production request code must use [`Self::with_db`] so `PostgreSQL` never executes on a
    /// Tokio runtime thread.
    pub(crate) fn lock_db(&self) -> Result<MutexGuard<'_, DatabaseConnection>, ApiError> {
        self.db.lock().map_err(|poisoned| {
            eprintln!("state db mutex poisoned: {poisoned}");
            ApiError::StatePoisoned
        })
    }
}
