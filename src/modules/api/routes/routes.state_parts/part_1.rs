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
