use std::{
    fs,
    ops::{Deref, DerefMut},
    sync::{Mutex, MutexGuard},
};

use postgres::{Client, NoTls};
use reqwest::Client as HttpClient;

use crate::modules::api::{
    migrations,
    service::{ApiError, Settings},
};

/// A synchronous `PostgreSQL` client whose teardown is kept off Tokio runtime threads.
pub(crate) struct DatabaseConnection(Option<Client>);

impl DatabaseConnection {
    /// Performs the `new` internal operation.
    const fn new(client: Client) -> Self {
        Self(Some(client))
    }
}

impl Deref for DatabaseConnection {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref().expect("database connection is present")
    }
}

impl DerefMut for DatabaseConnection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.as_mut().expect("database connection is present")
    }
}

#[expect(
    clippy::missing_trait_methods,
    reason = "DatabaseConnection has no pinned state"
)]
impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        if let Some(client) = self.0.take() {
            std::mem::drop(std::thread::spawn(move || drop(client)).join());
        }
    }
}

/// App state data used by the product API server.
pub struct AppState {
    /// Db value for this API data type.
    pub(crate) db: Mutex<DatabaseConnection>,
    /// Settings value for this API data type.
    pub(crate) settings: Settings,
    /// Client value for this API data type.
    pub(crate) client: HttpClient,
}

impl AppState {
    /// Creates application state and initializes durable storage.
    ///
    /// # Errors
    ///
    /// Returns an error if required directories cannot be created, the database
    /// cannot be connected, or schema initialization fails.
    pub fn new(settings: Settings) -> Result<Self, ApiError> {
        fs::create_dir_all(&settings.artifacts_dir)?;
        let database_url = settings.database_url.clone();
        // `postgres::Client` is synchronous and internally drives a Tokio runtime. Create it
        // off the Axum runtime thread so startup remains safe when `AppState::new` is called
        // from the async server bootstrap.
        let db = std::thread::spawn(move || {
            let mut db = Client::connect(&database_url, NoTls)?;
            migrations::run(&mut db)?;
            Ok::<Client, ApiError>(db)
        })
        .join()
        .map_err(|_worker_panic| {
            ApiError::Configuration("database initialization worker panicked".to_string())
        })??;
        Ok(Self {
            db: Mutex::new(DatabaseConnection::new(db)),
            settings,
            client: HttpClient::new(),
        })
    }

    /// Runs one synchronous `PostgreSQL` operation away from Tokio runtime threads.
    ///
    /// The `postgres` crate owns an internal Tokio runtime and calls `block_on` for every
    /// query. Calling it from an Axum handler therefore panics with a nested-runtime error.
    /// Keeping the mutable connection behind this boundary also prevents a database-operation
    /// panic from poisoning the shared connection lock.
    ///
    /// # Errors
    ///
    /// Returns the operation error, a lock-poisoning error, or a configuration error when the
    /// dedicated database worker panics.
    pub(crate) fn with_db<T>(
        &self,
        operation: impl FnOnce(&mut Client) -> Result<T, ApiError> + Send,
    ) -> Result<T, ApiError>
    where
        T: Send,
    {
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let mut db = self.lock_db()?;
                    operation(&mut db)
                })
                .join()
                .map_err(|_panic| {
                    ApiError::Configuration("database operation worker panicked".to_string())
                })?
        })
    }

    /// Runs a synchronous database operation on a scoped worker with a caller-supplied error type.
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
                    let mut db = self.lock_db().map_err(&map_lock_error)?;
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
