use postgres::Client;

use super::AppState;
use crate::modules::api::service::{ApiError, routes_state_database::DatabaseConnection};

impl AppState {
    /// Locks the database connection and reconnects first if the server closed it.
    ///
    /// Call it only off Tokio runtime threads: the liveness check runs a query.
    pub(crate) fn lock_live_db(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, DatabaseConnection>, ApiError> {
        let mut db = self.lock_db()?;
        db.reconnect_if_closed(&self.settings.database_url)?;
        Ok(db)
    }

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
                        self.lock_live_db().map_err(&map_lock_error)?;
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
