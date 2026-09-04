use postgres::Client;

use super::AppState;
use crate::modules::api::service::{ApiError, routes_state_database::DatabaseConnection};

impl AppState {
    /// Runs a synchronous database operation with a caller-supplied error type.
    pub(crate) fn with_db_mapped<T, E>(
        &self,
        operation: impl FnOnce(&mut Client) -> Result<T, E> + Send,
        map_lock_error: impl Fn(ApiError) -> E + Send + Sync,
    ) -> Result<T, E>
    where
        T: Send,
        E: Send,
    {
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let mut db: std::sync::MutexGuard<'_, DatabaseConnection> =
                        self.lock_db().map_err(&map_lock_error)?;
                    operation(&mut db)
                })
                .join()
                .map_err(|_panic| {
                    map_lock_error(ApiError::Configuration(
                        "database operation worker panicked".to_string(),
                    ))
                })?
        })
    }
}
