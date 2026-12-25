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

    /// Counts one `with_db` call on the current thread; a no-op outside tests.
    #[cfg_attr(
        not(test),
        expect(clippy::missing_const_for_fn, reason = "only the test build counts calls")
    )]
    pub(super) fn count_with_db_call() {
        #[cfg(test)]
        WITH_DB_CALLS.with(|calls| calls.set(calls.get() + 1));
    }

    /// Returns how many `with_db` calls the current thread has made.
    #[cfg(test)]
    pub(crate) fn with_db_calls_on_this_thread() -> usize {
        WITH_DB_CALLS.with(std::cell::Cell::get)
    }
}

#[cfg(test)]
thread_local! {
    /// Counts `with_db` calls per test thread, so parallel tests do not share a count.
    static WITH_DB_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
