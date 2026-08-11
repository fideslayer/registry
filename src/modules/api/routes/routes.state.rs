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

    /// Locks the database connection, logging the poison error instead of
    /// discarding it if a previous panic while holding the lock poisoned it.
    ///
    /// # Errors
    ///
    /// Returns `ApiError::StatePoisoned` if the lock is poisoned.
    pub(crate) fn lock_db(&self) -> Result<MutexGuard<'_, DatabaseConnection>, ApiError> {
        self.db.lock().map_err(|poisoned| {
            eprintln!("state db mutex poisoned: {poisoned}");
            ApiError::StatePoisoned
        })
    }
}
